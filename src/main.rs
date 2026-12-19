use std::fs::File;
use std::io::Read;
use ferry_ap::multiworld_parsing::Multiworld;

fn main() {
    let mut ap_file = File::open("/home/victor/Documents/Apps/Archipelago/output/AP_36212601253313407143/AP_36212601253313407143.archipelago").unwrap();
    let mut contents = Vec::new();
    ap_file.read_to_end(&mut contents).unwrap();
    let ap_multiworld = Multiworld::new_from_archipelago_file(&contents).unwrap();

    println!("{:?}", ap_multiworld);
}
