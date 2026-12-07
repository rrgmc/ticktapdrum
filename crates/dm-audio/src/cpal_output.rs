//! The audio output everywhere but Android: cpal's default output device.
//!
//! On Android the output is opened by the `aaudio` module instead.

use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};

use crate::{AudioError, OpenOutput, Renderer, SoundFont, latency_frames};

/// The stream that keeps the audio callback running.
pub(crate) type Stream = cpal::Stream;

/// The output latency of one callback in frames: from the callback to the predicted playback of
/// its first frame. Falls back to `buffer_frames`, the length of the callback's buffer, if the
/// timestamps give zero or more than `MAX_PLAUSIBLE_LATENCY_SECONDS`.
fn callback_latency(
    info: &cpal::OutputCallbackInfo,
    sample_rate: f64,
    buffer_frames: usize,
) -> u32 {
    let timestamp = info.timestamp();
    let seconds = timestamp
        .playback
        .duration_since(timestamp.callback)
        .as_secs_f64();
    latency_frames(seconds, sample_rate, buffer_frames)
}

/// Opens cpal's default output device and starts a stream that the renderer fills.
pub(crate) fn open_output(soundfont: &Arc<SoundFont>) -> Result<OpenOutput, AudioError> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| AudioError::Device("no default output device".into()))?;
    let supported = device
        .default_output_config()
        .map_err(|e| AudioError::Device(format!("default output config: {e}")))?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let (commands, mut renderer) = Renderer::new(soundfont, config.sample_rate)?;
    let status = Arc::clone(&renderer.status);
    let midi_events = renderer.take_midi_events();
    let live_hits = renderer.take_live_hits();
    let heard_hits = renderer.take_heard_hits();

    let stream = match format {
        SampleFormat::F32 => build::<f32>(&device, config, renderer),
        SampleFormat::I16 => build::<i16>(&device, config, renderer),
        SampleFormat::I32 => build::<i32>(&device, config, renderer),
        SampleFormat::U16 => build::<u16>(&device, config, renderer),
        SampleFormat::F64 => build::<f64>(&device, config, renderer),
        other => Err(AudioError::Device(format!(
            "unsupported sample format {other}"
        ))),
    }?;
    stream
        .play()
        .map_err(|e| AudioError::Device(format!("start the stream: {e}")))?;

    let buffer_frames = stream.buffer_size().ok();
    log::info!(
        "audio output: {} Hz, {} channels, {format}, device buffer {:?} frames",
        config.sample_rate,
        config.channels,
        buffer_frames
    );
    Ok(OpenOutput {
        stream,
        commands,
        status,
        sample_rate: config.sample_rate,
        channels: config.channels,
        buffer_frames,
        midi_events,
        live_hits,
        heard_hits,
    })
}

/// Builds an output stream of sample type `T` that the renderer fills.
fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut renderer: Renderer,
) -> Result<Stream, AudioError>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = usize::from(config.channels);
    let sample_rate = f64::from(config.sample_rate);
    device
        .build_output_stream(
            config,
            move |data: &mut [T], info: &cpal::OutputCallbackInfo| {
                let frames = data.len() / channels.max(1);
                renderer.set_latency(callback_latency(info, sample_rate, frames));
                renderer.render(data, channels);
            },
            |e| log::warn!("audio stream error: {e}"),
            None,
        )
        .map_err(|e| AudioError::Device(format!("build the stream: {e}")))
}
