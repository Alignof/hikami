//! HS-mode level initialization.

use crate::linker::{_end_heap, _hypervisor_end, _hypervisor_start, _stack_start, _start_heap};
use crate::target_board::BOARD;
use crate::trap::hstrap_vector;
use crate::{ALLOCATOR, GUEST_INITRD};
use hikami_core::guest::context::ContextData;
use hikami_core::h_extension::csrs::{
    VsInterruptKind, hcounteren, hedeleg, hedeleg::ExceptionKind, hgatp, hideleg, hie, hstatus,
    hvip, vsatp,
};
use hikami_core::h_extension::instruction::hfence_gvma_all;
use hikami_core::memmap::{
    GuestPhysicalAddress, HostPhysicalAddress, page_table::sv39x4::root_page_table_addr,
};
use hikami_core::{HYPERVISOR, Hypervisor};

use core::arch::asm;

use riscv::register::{sepc, sie, sscratch, sstatus, sstatus::FS, stvec};

/// Write a string to the UART of Jupiter2 (8250, reg-shift 2) without the SBI.
#[cfg(feature = "jupiter2")]
fn early_uart_puts(s: &str) {
    /// Base address of `serial@d4017000` (UART0).
    const UART_BASE: usize = 0xd401_7000;
    /// Transmit holding register.
    const THR: usize = UART_BASE;
    /// Line status register (offset 5 << 2).
    const LSR: usize = UART_BASE + 0x14;
    /// LSR: transmit holding register empty.
    const LSR_THRE: u32 = 0x20;

    for byte in s.bytes() {
        unsafe {
            while core::ptr::read_volatile(LSR as *const u32) & LSR_THRE == 0 {}
            core::ptr::write_volatile(THR as *mut u32, u32::from(byte));
        }
    }
}

/// Entry point to HS-mode.
#[inline(never)]
pub extern "C" fn hstart(hart_id: usize, dtb_addr: usize) -> ! {
    use hikami_core::h_extension::csrs::{henvcfg, hstateen0};
    use hikami_core::isa::has_extension;

    // TODO: remove after bring-up. Write to the UART directly to tell whether hikami
    // gets control even when the SBI console prints nothing.
    #[cfg(feature = "jupiter2")]
    early_uart_puts("hikami: entered hstart\r\n");

    crate::println!("welcome to hikami");
    crate::println!(
        "hart_id: {}, dtb address: {:#x}, initrd address: {:#x}",
        hart_id,
        dtb_addr,
        GUEST_INITRD.as_ptr() as usize
    );

    // dtb_addr test and hint for register usage.
    assert_ne!(dtb_addr, 0);

    // clear bss section
    unsafe {
        use crate::linker::{_end_bss, _start_bss};
        use core::ptr::addr_of;

        core::slice::from_raw_parts_mut(
            addr_of!(_start_bss).cast_mut(),
            addr_of!(_end_bss) as usize - addr_of!(_start_bss) as usize,
        )
        .fill(0);
    }

    unsafe {
        // Initialize global allocator
        ALLOCATOR.lock().init(
            core::ptr::addr_of_mut!(_start_heap),
            // `_hv_heap_size` is an absolute symbol, and PC-relative addressing cannot reach it
            // when hikami is linked more than 2 GiB away from address 0 (e.g. Jupiter2).
            core::ptr::addr_of!(_end_heap) as usize - core::ptr::addr_of!(_start_heap) as usize,
        );
    }

    // parse device tree
    let device_tree = unsafe {
        match fdt::Fdt::from_ptr(dtb_addr as *const u8) {
            Ok(fdt) => fdt,
            Err(e) => panic!("{}", e),
        }
    };

    // enable bits of the extensions that the host device tree lists.
    if has_extension(&device_tree, hart_id, "sstc") {
        henvcfg::set_stce();
    }
    if has_extension(&device_tree, hart_id, "ssccfg") {
        henvcfg::set_cde();
    }
    if has_extension(&device_tree, hart_id, "zicboz") {
        henvcfg::set_cbze();
    }
    if has_extension(&device_tree, hart_id, "zicbom") {
        henvcfg::set_cbcfe();
    }

    if has_extension(&device_tree, hart_id, "smstateen") {
        hstateen0::all_state_set();
        hstateen0::clear_envcfg();
    }

    // clear all hs-mode to vs-mode interrupts.
    hvip::clear(VsInterruptKind::External);
    hvip::clear(VsInterruptKind::Timer);
    hvip::clear(VsInterruptKind::Software);

    // disable address translation.
    vsatp::write(0);

    // enable all hs-mode interrupts
    unsafe {
        sie::set_sext();
        sie::set_ssoft();
        sie::set_stimer();
    }

    // set hie = 0x444
    hie::set(VsInterruptKind::External);
    hie::set(VsInterruptKind::Timer);
    hie::set(VsInterruptKind::Software);

    // enable hypervisor counter
    hcounteren::set(0xffff_ffff);

    // enable supervisor counter
    unsafe {
        asm!("csrw scounteren, {bits}", bits = in(reg) 0xffff_ffff_u32);
    }

    // specify delegation exception kinds.
    hedeleg::write(
        ExceptionKind::InstructionAddressMissaligned as usize
            | ExceptionKind::Breakpoint as usize
            | ExceptionKind::EnvCallFromUorVU as usize
            | ExceptionKind::InstructionPageFault as usize
            | ExceptionKind::LoadPageFault as usize
            | ExceptionKind::StoreAmoPageFault as usize,
    );
    // specify delegation interrupt kinds.
    hideleg::write(
        VsInterruptKind::External as usize
            | VsInterruptKind::Timer as usize
            | VsInterruptKind::Software as usize,
    );

    vsmode_setup(hart_id, HostPhysicalAddress(dtb_addr), device_tree);
}

/// Setup for VS-mode
///
/// * Setup page table
fn vsmode_setup(hart_id: usize, dtb_addr: HostPhysicalAddress, device_tree: fdt::Fdt) -> ! {
    // enable two-level address translation
    hgatp::set(hgatp::Mode::Sv39x4, 0, root_page_table_addr().raw() >> 12);
    hfence_gvma_all();

    // initialize hypervisor data
    let mut hypervisor = HYPERVISOR.lock();
    hypervisor.get_or_init(|| {
        Hypervisor::new(
            device_tree,
            dtb_addr,
            HostPhysicalAddress(core::ptr::addr_of!(_hypervisor_start) as usize)
                ..HostPhysicalAddress(core::ptr::addr_of!(_hypervisor_end) as usize),
        )
    });

    // create and register a new guest
    let (guest_hart_id, guest_entry_point) = hypervisor.get_mut().unwrap().register_new_guest(
        hart_id,
        HostPhysicalAddress(core::ptr::addr_of!(_stack_start) as usize),
        &BOARD,
    );

    // initialize emulate_extension data
    extension_manager::initialize!();

    unsafe {
        // sstatus.SUM = 1, sstatus.SPP = 0
        sstatus::set_sum();
        sstatus::set_spp(sstatus::SPP::Supervisor);
        // sstatus.fs = 1
        sstatus::set_fs(FS::Initial);

        // hstatus.spv = 1 (enable V bit when sret executed)
        hstatus::set_spv();

        // set entry point
        sepc::write(guest_entry_point.raw());

        // set trap vector
        assert!((hstrap_vector as *const fn() as usize).is_multiple_of(4));
        stvec::write(stvec::Stvec::new(
            hstrap_vector as *const fn() as usize,
            stvec::TrapMode::Direct,
        ));

        let mut context = hypervisor.get().unwrap().guest().context;
        context.set_sepc(sepc::read());

        // set sstatus value to context
        let mut sstatus_val;
        asm!("csrr {}, sstatus", out(reg) sstatus_val);
        context.set_sstatus(sstatus_val);
    }

    let guest_dtb_addr = hypervisor.get().unwrap().guest().guest_dtb_addr();

    // release HYPERVISOR lock
    drop(hypervisor);

    hart_entry(guest_hart_id, guest_dtb_addr);
}

/// Entry for guest (VS-mode).
#[inline(never)]
fn hart_entry(guest_hart_id: usize, dtb_addr: GuestPhysicalAddress) -> ! {
    // acquire hypervisor data
    let hypervisor = HYPERVISOR.lock();
    let stack_top = hypervisor.get().unwrap().guest().stack_top();
    // release HYPERVISOR lock
    drop(hypervisor);

    // init guest stack pointer is don't care
    unsafe {
        sscratch::write(0);
    }

    crate::println!(
        "Guest start (guest hart: {}, device tree: {:#x})",
        guest_hart_id,
        dtb_addr.raw()
    );
    unsafe {
        // enter VS-mode
        asm!(
            ".align 4
            fence.i

            // set sp to scratch stack top
            mv sp, {stack_top}  
            addi sp, sp, -{HS_CONTEXT_SIZE}

            // restore sstatus 
            ld t0, 32*8(sp)
            csrw sstatus, t0

            // restore pc
            ld t1, 33*8(sp)
            csrw sepc, t1

            // restore registers
            ld ra, 1*8(sp)
            ld gp, 3*8(sp)
            ld tp, 4*8(sp)
            ld t0, 5*8(sp)
            ld t1, 6*8(sp)
            ld t2, 7*8(sp)
            ld s0, 8*8(sp)
            ld s1, 9*8(sp)
            // a0 -> hart_id
            // a1 -> dtb_addr
            ld a2, 12*8(sp)
            ld a3, 13*8(sp)
            ld a4, 14*8(sp)
            ld a5, 15*8(sp)
            ld a6, 16*8(sp)
            ld a7, 17*8(sp)
            ld s2, 18*8(sp)
            ld s3, 19*8(sp)
            ld s4, 20*8(sp)
            ld s5, 21*8(sp)
            ld s6, 22*8(sp)
            ld s7, 23*8(sp)
            ld s8, 24*8(sp)
            ld s9, 25*8(sp)
            ld s10, 26*8(sp)
            ld s11, 27*8(sp)
            ld t3, 28*8(sp)
            ld t4, 29*8(sp)
            ld t5, 30*8(sp)
            ld t6, 31*8(sp)

            // swap HS-mode sp for original mode sp.
            addi sp, sp, {HS_CONTEXT_SIZE}
            csrrw sp, sscratch, sp

            sret
            ",
            HS_CONTEXT_SIZE = const size_of::<ContextData>(),
            in("a0") guest_hart_id,
            in("a1") dtb_addr.raw(),
            stack_top = in(reg) stack_top.raw(),
            options(noreturn)
        );
    }
}
