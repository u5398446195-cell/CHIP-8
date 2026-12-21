mod window;

use window::window;
use chip_8::chip::Chipe;


fn main(){
let mut chip = Chipe::new();
chip.load_rom("roms/dinorun.ch8");
window(&mut chip);
}