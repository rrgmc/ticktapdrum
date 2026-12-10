//! The audio output everywhere but Android: cpal's default output device via `sm-audio-out`.
//!
//! On Android the output is opened by the `aaudio` module instead.

use std::sync::Arc;

use cpal::traits::{DeviceTrait, StreamTrait};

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
    let (device, _default_id) = sm_audio_out::default_output_device(&host)
        .map_err(|e| AudioError::Device(e.to_string()))?;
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

    let channels = usize::from(config.channels);
    let sample_rate = f64::from(config.sample_rate);
    let stream = sm_audio_out::build_f32_stream(
        &device,
        config,
        format,
        move |data: &mut [f32], info: &cpal::OutputCallbackInfo| {
            let frames = data.len() / channels.max(1);
            renderer.set_latency(callback_latency(info, sample_rate, frames));
            renderer.render(data, channels);
        },
        |e| {
            if sm_audio_out::ends_the_stream(e.kind()) {
                tracing::warn!("audio stream ended: {e}");
            } else {
                tracing::warn!("audio stream error: {e}");
            }
        },
        Some(sm_audio_out::ACTIVATION_TIMEOUT),
    )
    .map_err(|e| AudioError::Device(format!("build the stream: {e}")))?;
    stream
        .play()
        .map_err(|e| AudioError::Device(format!("start the stream: {e}")))?;

    let buffer_frames = stream.buffer_size().ok();
    tracing::info!(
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
