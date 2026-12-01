//! Milk-V Jupiter2
//!
//! Milk-V Jupiter2 is a Pico-ITX device powered by `SpacemiT` K3.
//! [https://milkv.io/ja/docs/jupiter2/overview](https://milkv.io/ja/docs/jupiter2/overview)

use hikami_core::board::Board;
use hikami_core::memmap::GuestPhysicalAddress;

/// Guest kernel image
#[unsafe(link_section = ".guest_kernel")]
static GUEST_KERNEL: [u8; include_bytes!("../../guest_image/jupiter2/vmlinux").len()] =
    *include_bytes!("../../guest_image/jupiter2/vmlinux");

/// Device tree blob for hart id 0 that is passed to guest
#[unsafe(link_section = ".guest_dtb")]
static GUEST_DTB_CORE0: [u8; include_bytes!("../../guest_image/jupiter2/cpu0.dtb").len()] =
    *include_bytes!("../../guest_image/jupiter2/cpu0.dtb");
/// Device tree blob for hart id 1 that is passed to guest
#[unsafe(link_section = ".guest_dtb")]
static GUEST_DTB_CORE1: [u8; include_bytes!("../../guest_image/jupiter2/cpu1.dtb").len()] =
    *include_bytes!("../../guest_image/jupiter2/cpu1.dtb");
/// Device tree blob for hart id 2 that is passed to guest
#[unsafe(link_section = ".guest_dtb")]
static GUEST_DTB_CORE2: [u8; include_bytes!("../../guest_image/jupiter2/cpu2.dtb").len()] =
    *include_bytes!("../../guest_image/jupiter2/cpu2.dtb");
/// Device tree blob for hart id 3 that is passed to guest
#[unsafe(link_section = ".guest_dtb")]
static GUEST_DTB_CORE3: [u8; include_bytes!("../../guest_image/jupiter2/cpu3.dtb").len()] =
    *include_bytes!("../../guest_image/jupiter2/cpu3.dtb");
/// Device tree blob for hart id 4 that is passed to guest
#[unsafe(link_section = ".guest_dtb")]
static GUEST_DTB_CORE4: [u8; include_bytes!("../../guest_image/jupiter2/cpu4.dtb").len()] =
    *include_bytes!("../../guest_image/jupiter2/cpu4.dtb");
/// Device tree blob for hart id 5 that is passed to guest
#[unsafe(link_section = ".guest_dtb")]
static GUEST_DTB_CORE5: [u8; include_bytes!("../../guest_image/jupiter2/cpu5.dtb").len()] =
    *include_bytes!("../../guest_image/jupiter2/cpu5.dtb");
/// Device tree blob for hart id 6 that is passed to guest
#[unsafe(link_section = ".guest_dtb")]
static GUEST_DTB_CORE6: [u8; include_bytes!("../../guest_image/jupiter2/cpu6.dtb").len()] =
    *include_bytes!("../../guest_image/jupiter2/cpu6.dtb");
/// Device tree blob for hart id 7 that is passed to guest
#[unsafe(link_section = ".guest_dtb")]
static GUEST_DTB_CORE7: [u8; include_bytes!("../../guest_image/jupiter2/cpu7.dtb").len()] =
    *include_bytes!("../../guest_image/jupiter2/cpu7.dtb");

/// Board configuration of Milk-V Jupiter2.
pub static BOARD: Board = Board {
    guest_kernel: &GUEST_KERNEL,
    // First 2 MiB aligned address after the firmware reserved region (0x1_0000_0000..0x1_0200_0000).
    guest_kernel_base: GuestPhysicalAddress(0x1_0200_0000),
    guest_dtbs: &[
        &GUEST_DTB_CORE0,
        &GUEST_DTB_CORE1,
        &GUEST_DTB_CORE2,
        &GUEST_DTB_CORE3,
        &GUEST_DTB_CORE4,
        &GUEST_DTB_CORE5,
        &GUEST_DTB_CORE6,
        &GUEST_DTB_CORE7,
    ],
    // Unused gap inside the hypervisor region, which is mapped neither as guest DRAM nor as devices.
    guest_dtb_base: GuestPhysicalAddress(0x1_6080_0000),
    guest_initrd: &crate::GUEST_INITRD,
};
