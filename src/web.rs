// Version web : fonctions appelées depuis JavaScript (docs/index.html).
// Même boucle que window.rs, mais c'est le navigateur qui appelle frame() 60 fois par seconde.

use std::sync::Mutex;

use crate::chip::Chipe;

const WIDTH: usize = 64;
const HEIGHT: usize = 32;
const MAX_ROM: usize = 4096 - 0x200;

static CHIP: Mutex<Option<Chipe>> = Mutex::new(None);
static ROM: Mutex<[u8; MAX_ROM]> = Mutex::new([0; MAX_ROM]);
static PIXELS: Mutex<[u32; WIDTH * HEIGHT]> = Mutex::new([0; WIDTH * HEIGHT]);

// Adresse où JavaScript copie la ROM avant d'appeler load()
#[unsafe(no_mangle)]
pub extern "C" fn rom_ptr() -> *mut u8 {
    ROM.lock().unwrap().as_mut_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn rom_max_len() -> usize {
    MAX_ROM
}

// Redémarre la machine avec les `len` premiers octets copiés dans ROM
#[unsafe(no_mangle)]
pub extern "C" fn load(len: usize) {
    let rom = ROM.lock().unwrap();
    let mut chip = Chipe::new();
    chip.load_bytes(&rom[..len.min(MAX_ROM)]);
    *CHIP.lock().unwrap() = Some(chip);
}

// key : 0x0 à 0xF, down : 1 = appuyée, 0 = relâchée
#[unsafe(no_mangle)]
pub extern "C" fn set_key(key: usize, down: u32) {
    if key >= 16 {
        return;
    }
    if let Some(chip) = CHIP.lock().unwrap().as_mut() {
        chip.keys[key] = down != 0;
    }
}

// Une image : 15 instructions, les timers, puis l'écran en pixels RGBA
#[unsafe(no_mangle)]
pub extern "C" fn frame() {
    let mut guard = CHIP.lock().unwrap();
    let Some(chip) = guard.as_mut() else { return };

    for _ in 0..15 {
        let opcode = chip.fetch();
        chip.execute(opcode);
    }
    chip.tick_timers();

    let mut pixels = PIXELS.lock().unwrap();
    for (i, &allume) in chip.display.iter().enumerate() {
        // octets en mémoire : R, G, B, A -> blanc ou noir opaque
        pixels[i] = if allume { 0xFFFF_FFFF } else { 0xFF00_0000 };
    }
}

// Adresse des 64 × 32 pixels, lue par JavaScript pour dessiner le canvas
#[unsafe(no_mangle)]
pub extern "C" fn pixels_ptr() -> *const u32 {
    PIXELS.lock().unwrap().as_ptr()
}
