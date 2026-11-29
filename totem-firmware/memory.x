/* Seeed XIAO nRF52840 with the Adafruit UF2 bootloader and SoftDevice S140 v7.
 * 0x00000-0x27000: MBR + SoftDevice (kept intact, forwards interrupts to us)
 * 0x27000-0xED000: application (same partition ZMK uses)
 * 0xED000-0x100000: user storage + bootloader
 * The MBR reserves the first 8 bytes of RAM. */
MEMORY
{
  FLASH : ORIGIN = 0x00027000, LENGTH = 0xC6000
  RAM   : ORIGIN = 0x20000008, LENGTH = 0x3FFF8
}
