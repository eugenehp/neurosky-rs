//! Example: capture ~4 seconds of raw EEG and print basic stats.
use neurosky::prelude::*;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    let ports = MindWaveDevice::find()?;
    if ports.is_empty() { eprintln!("No device found."); return Ok(()); }
    println!("Opening {}…", ports[0]);
    let mut device = MindWaveDevice::open(&ports[0])?;
    device.auto_connect()?;

    let target = (RAW_SAMPLING_RATE * 4) as usize;
    let mut samples: Vec<i16> = Vec::with_capacity(target);
    let mut extractor = BandPowerExtractor::new(RAW_SAMPLING_RATE as f64, 50.0, RAW_SAMPLING_RATE as usize);

    println!("Capturing {} raw samples (~4 s)…", target);
    while samples.len() < target {
        for pkt in device.read()? {
            if let Packet::RawValue(v) = pkt {
                samples.push(v);
                extractor.push(v);
            }
        }
    }

    let min = samples.iter().copied().min().unwrap_or(0);
    let max = samples.iter().copied().max().unwrap_or(0);
    let mean: f64 = samples.iter().map(|&v| v as f64).sum::<f64>() / samples.len() as f64;
    let rms: f64  = (samples.iter().map(|&v| (v as f64).powi(2)).sum::<f64>()
                     / samples.len() as f64).sqrt();

    println!("\nCaptured {} samples", samples.len());
    println!("  min={min}  max={max}  mean={mean:.1}  RMS={rms:.1}");

    let bp = extractor.current().normalised();
    println!("\nBand powers (normalised):");
    println!("  δ Delta  {:.1}%", bp.delta * 100.0);
    println!("  θ Theta  {:.1}%", bp.theta * 100.0);
    println!("  α Alpha  {:.1}%", bp.alpha * 100.0);
    println!("  β Beta   {:.1}%", bp.beta  * 100.0);
    println!("  γ Gamma  {:.1}%", bp.gamma * 100.0);
    Ok(())
}
