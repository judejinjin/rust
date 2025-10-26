/* Memory layout for a generic ARM Cortex-M microcontroller */
MEMORY
{
  /* Example memory layout - adjust for your specific microcontroller */
  FLASH : ORIGIN = 0x08000000, LENGTH = 256K
  RAM : ORIGIN = 0x20000000, LENGTH = 64K
}