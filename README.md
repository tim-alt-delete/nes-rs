# About
An NES emulator written in Rust.

# Resources
https://en.wikipedia.org/wiki/MOS_Technology_6502

https://6502.org/tutorials/6502opcodes.html

https://www.nesdev.org/NESDoc.pdf


## Recommended order (beginner-friendly)

1. Learn basics
   - **Languages:** pick one (C/C++/Rust recommended).  
   - **Tools:** build system, debugger, unit tests, simple graphics/audio library.

2. Start small: CPU core first
   - Implement the 6502-like CPU (Ricoh 2A03/2A07 variant) **without interrupts** or DMA.  
   - Support registers, addressing modes, all instructions, and flags. Add an instruction tracer and unit tests.

3. Memory map & NROM cartridge
   - Add a simple memory map and implement NROM (mapper 0) PRG/CHR loading from ROM files.  
   - Implement read/write handlers for RAM, ROM, and open bus behavior.

4. PPU basics (rendering later)
   - Implement PPU registers/state and name/attribute/tile memory access.  
   - Emulate PPU memory (VRAM, palette RAM, OAM) and basic registers (PPUCTRL, PPUMASK, PPUSTATUS, OAMDMA).  
   - Don’t render pixels yet — just ensure CPU↔PPU reads/writes behave.

5. Clocking & synchronization
   - Implement a timing model: CPU runs at 1/3 the PPU rate (NTSC). Step the PPU each CPU cycle accordingly.  
   - Implement scanline/frame timing and VBlank flag behavior.

6. Basic rendering
   - Render background and sprites later per-scanline using fetched nametable/tile data. Start with background only.  
   - Implement palette lookup and output VGA pixels via your graphics library.

7. APU (sound) and controller I/O
   - Implement controller reads (joypad) and simple APU channels or stub the APU to get started; add full APU later.

8. DMA, OAM, and sprite limitations
   - Implement OAMDMA, sprite evaluation (8-sprite limit), sprite priority, and sprite zero hit behavior.

9. Interrupts & edge cases
   - Add NMI (VBlank), IRQ behavior, and all CPU/PPU timing edge cases required by test ROMs.

10. Testing & compatibility
   - Use NES test ROMs (CPU and PPU test suites). Iterate on accuracy, add missing quirks discovered by tests.

11. Expand mappers & features
   - Once NROM works, implement common mappers (MMC1, UxROM, CNROM, etc.) one at a time.  
   - Implement full APU, sample-based audio, and other refinements.

Practical tips
- Build incrementally and keep a good test harness.  
- Start with playability, then add accuracy.  
- Read reference docs (6502 instruction set, NESdev wiki) and study small open-source emulators for ideas.  
- Expect many subtle timing/quirk bugs; test ROMs speed up debugging.

If you want, I can give a minimal starter checklist with specific milestones and recommended test ROMs.