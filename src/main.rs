use core::time::Duration;
use rodio::{
    Player, SampleRate,
    source::{SignalGenerator, SineWave, Source},
};
use std::f32::consts::PI;

fn main() {
    // sine.wav
    let sine_source = SineWave::new(440.0)
        .take_duration(Duration::from_secs_f32(1.0))
        .amplify(0.25);
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 48000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create("sine.wav", spec).unwrap();
    for sample in sine_source {
        writer
            .write_sample((sample * i16::MAX as f32) as i16)
            .unwrap();
    }
    writer.finalize().unwrap();

    // clipped.wav
    let clipped_base_wave = SineWave::new(440.0)
        .take_duration(Duration::from_secs_f32(1.0))
        .amplify(0.5);
    let clipped_source = clipped_base_wave
        .map(|sample: f32| (sample * i16::MAX as f32).clamp(-8192.0, 8192.0) as i16)
        .collect::<Vec<i16>>();
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 48000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create("clipped.wav", spec).unwrap();
    for sample in clipped_source {
        writer.write_sample(sample).unwrap();
    }
    writer.finalize().unwrap();

    // Play
    let mut sink_handle =
        rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
    sink_handle.log_on_drop(false);
    let player = Player::connect_new(sink_handle.mixer());
    let source = SignalGenerator::with_function(SampleRate::new(48000).unwrap(), 440.0, |t| {
        ((t * 2.0 * PI).sin() * i16::MAX as f32).clamp(-8192.0, 8192.0) / i16::MAX as f32
    })
    .take_duration(Duration::from_secs_f32(1.0));
    player.append(source);
    player.sleep_until_end();
}
