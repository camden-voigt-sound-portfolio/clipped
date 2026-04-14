# Clipped WAV

This is a simple project that produces two wave files. The first, sine.wav, writes a simple sine wave. Next, is a clipped.wav which is a sin wave with a higher amplitude that is hard clipped at half its height. Finally, I play the clipped sound produced.

I wrote this project in Rust using the Rodio and Hound crates to create sound samples and write the wav files. I referenced the crate and rust docs and copied some of their sample code.

## How to run

To compile and run simply use the following command

`cargo run --release`

__Note__: This will overwrite the current sine.wave and clipped.wav files.
