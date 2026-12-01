/* Memory layout of hikami on Milk-V Jupiter2 (SpacemiT K3). Included from link.x. */

MEMORY
{
  FLASH (rx) : ORIGIN = 0x160000000, LENGTH = 2M
  BOOT_RAM (rw) : ORIGIN = 0x160200000, LENGTH = 6M
  RAM_HEAP (rwx) : ORIGIN = 0x161000000, LENGTH = 240M
  RAM (rwx) : ORIGIN = 0x170000000, LENGTH = 248M
  L2_LIM (rw) : ORIGIN = 0x17f800000, LENGTH = 8M
}

/*
 * DRAM is 0x1_0000_0000..0x5_0000_0000 (16 GiB).
 * 0x1_0000_0000..0x1_0200_0000 is reserved by OpenSBI and the rcpu/dpu firmware.
 * The DT that SPL passes (k3-pico-itx.dtb of U-Boot) declares only the first 2 GiB,
 * so hikami stays below 0x1_8000_0000 to be treated as host DRAM.
 *
 * FLASH (TEXT), 0x1_6000_0000..0x1_6020_0000 (SPL puts the host DT right after the text)
 * BOOT_RAM, 0x1_6020_0000..0x1_6080_0000
 * (unused, 0x1_6080_0000..0x1_6100_0000: GPA of the guest DTs)
 * RAM_HEAP (HEAP), 0x1_6100_0000..0x1_7000_0000
 * RAM (DATA, BSS), 0x1_7000_0000..0x1_7f80_0000
 * L2_LIM (STACK), 0x1_7f80_0000..0x1_8000_0000
 */

_hv_heap_size = 0xf000000;
_b_stack_size = 0x200000;
