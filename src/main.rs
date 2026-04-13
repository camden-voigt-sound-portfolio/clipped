use std::f32::consts::PI;

fn main() {
    // sine.wav
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 48000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create("sine.wav", spec).unwrap();
    for t in (0..48000).map(|x| x as f32 / 48000.0) {
        let sample = (t * 440.0 * 2.0 * PI).sin();
        let amplitude = (i16::MAX / 4) as f32;
        writer.write_sample((sample * amplitude) as i16).unwrap();
    }
    writer.finalize().unwrap();

    // clipped.wav
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 48000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create("clipped.wav", spec).unwrap();
    for t in (0..48000).map(|x| x as f32 / 48000.0) {
        let sample = (t * 440.0 * 2.0 * PI).sin();
        let amplitude = (i16::MAX / 2) as f32;
        writer
            .write_sample((sample * amplitude).clamp(-8192.0, 8192.0) as i16)
            .unwrap();
    }
    writer.finalize().unwrap();
}
