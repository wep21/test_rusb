fn main() {
    loop {
        for device in rusb::devices().unwrap().iter() {
            let device_desc = device.device_descriptor().unwrap();

            if device_desc.vendor_id() == 0x2bdf {
                println!(
                    "Hik: Bus {:03} Device {:03} ID {:04x}:{:04x}",
                    device.bus_number(),
                    device.address(),
                    device_desc.vendor_id(),
                    device_desc.product_id()
                );
            }
        }
        println!();
        std::thread::sleep(std::time::Duration::from_millis(1000));
    }
}
