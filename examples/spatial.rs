//! Plays a tone that pans slowly between the ears through AVFoundation, so macOS offers
//! Spatialize Stereo for it in Control Center on headphones that support it.
//!
//! The tone plays for 30 seconds and pauses for two seconds halfway through.
//!
//! Run with: `cargo run --example spatial`
//! With specific device: `cargo run --example spatial -- --device "coreaudio:device_uid"`

#[cfg(target_os = "macos")]
fn main() -> anyhow::Result<()> {
    use std::{thread, time::Duration};

    use clap::Parser;
    use cpal::{
        traits::{DeviceTrait, HostTrait, StreamTrait},
        OutputCallbackInfo,
    };

    #[derive(Parser, Debug)]
    #[command(version, about = "CPAL spatial audio example", long_about = None)]
    struct Opt {
        /// The audio device to use
        #[arg(short, long)]
        device: Option<String>,
    }

    let opt = Opt::parse();
    let host = cpal::default_host();
    let device = match opt.device {
        Some(id) => host.device_by_id(&id.parse()?),
        None => host.default_output_device(),
    }
    .expect("failed to find output device")
    .with_spatial_audio(true);
    println!("Output device: {}", device.id()?);

    let supported = device.default_output_config()?;
    anyhow::ensure!(
        supported.sample_format() == cpal::SampleFormat::F32,
        "this example plays f32, the device wants {}",
        supported.sample_format()
    );
    let config = supported.config();
    let rate = config.sample_rate as f32;
    let channels = config.channels as usize;
    let mut frame = 0u64;
    let stream = device.build_output_stream(
        config,
        move |data: &mut [f32], _: &OutputCallbackInfo| {
            for samples in data.chunks_mut(channels) {
                let time = frame as f32 / rate;
                let tone = (time * 330.0 * std::f32::consts::TAU).sin() * 0.2;
                // One sweep from left to right and back every eight seconds.
                let pan = (time * std::f32::consts::TAU / 8.0).sin() * 0.5 + 0.5;
                for (channel, sample) in samples.iter_mut().enumerate() {
                    *sample = match channel {
                        0 => tone * (1.0 - pan),
                        1 => tone * pan,
                        _ => 0.0,
                    };
                }
                frame += 1;
            }
        },
        |err| eprintln!("{err}"),
        None,
    )?;
    println!("Buffer: {} frames", stream.buffer_size()?);

    stream.play()?;
    thread::sleep(Duration::from_secs(14));
    println!("Pausing for two seconds");
    stream.pause()?;
    thread::sleep(Duration::from_secs(2));
    stream.play()?;
    thread::sleep(Duration::from_secs(14));
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("spatial audio is only available on macOS");
}
