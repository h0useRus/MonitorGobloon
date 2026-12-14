//! Lists the screens with their signal, HDR and DDC/CI values. Read-only: changes nothing.
//! `cargo run -p mg-platform --example displays`

fn main() {
    mg_platform::dpi_aware();
    for d in mg_platform::display::displays() {
        println!(
            "#{} {} [{:?}] {}x{} at {},{} primary={} {} Hz (best {}) bits={:?} (best {:?}) hdr={}/{}\n   key {}",
            d.number,
            d.name,
            d.port,
            d.rect.w,
            d.rect.h,
            d.rect.x,
            d.rect.y,
            d.primary,
            d.hz,
            d.best_hz,
            d.bits,
            d.best_bits,
            d.hdr_supported,
            d.hdr_on,
            d.key
        );
        let t = std::time::Instant::now();
        match mg_platform::ddc::Monitor::open(d.hmonitor) {
            Some(m) => {
                let caps = m.capabilities();
                println!(
                    "   caps ({} ms): {}",
                    t.elapsed().as_millis(),
                    caps.as_deref().unwrap_or("-")
                );
                for code in [0x10u8, 0x12, 0x14, 0x60, 0x62, 0xD6] {
                    println!("   vcp {code:02X}: {:?}", m.get(code));
                }
            }
            None => println!("   no DDC/CI"),
        }
    }
}
