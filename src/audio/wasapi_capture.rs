//! Native Windows system-audio capture using WASAPI render-endpoint loopback.
//! COM interfaces remain on the dedicated capture worker thread.
use crossbeam_channel::{bounded, Receiver, Sender, TrySendError};
use std::collections::VecDeque;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread::{self, JoinHandle};
use wasapi::{initialize_mta, AudioCaptureClient, DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};

pub struct NativeLoopbackCapture {
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    pub samples: Receiver<Vec<[f32; 2]>>,
}
impl NativeLoopbackCapture {
    pub fn start() -> anyhow::Result<Self> {
        let (tx, rx) = bounded::<Vec<[f32; 2]>>(24);
        let stop = Arc::new(AtomicBool::new(false));
        let worker_stop = stop.clone();
        let worker = thread::Builder::new().name("MultiAudio-WASAPI-loopback".into())
            .spawn(move || if let Err(error) = capture_loop(tx, worker_stop) {
                eprintln!("MultiAudio WASAPI loopback stopped: {error:#}");
            })?;
        Ok(Self { stop, worker: Some(worker), samples: rx })
    }
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() { let _ = worker.join(); }
    }
}
impl Drop for NativeLoopbackCapture { fn drop(&mut self) { self.stop(); } }

fn capture_loop(tx: Sender<Vec<[f32; 2]>>, stop: Arc<AtomicBool>) -> anyhow::Result<()> {
    initialize_mta();
    let enumerator = DeviceEnumerator::new()?;
    // Loopback opens a RENDER endpoint and initializes its stream in CAPTURE direction.
    let device = enumerator.get_default_device(Direction::Render)?;
    let mut client = device.get_iaudioclient()?;
    let format = WaveFormat::new(32, 32, SampleType::Float, 48_000, 2, None);
    let (_default_period, min_period) = client.get_device_period()?;
    client.initialize_client(&format, Direction::Capture,
        StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: min_period }, None)?;
    let event = client.set_get_eventhandle()?;
    let capture: AudioCaptureClient = client.get_audiocaptureclient()?;
    let mut bytes = VecDeque::<u8>::with_capacity(48_000 * 2 * 4 / 5);
    client.start_stream()?;
    let result = (|| -> anyhow::Result<()> {
        while !stop.load(Ordering::Acquire) {
            let _ = event.wait_for_event(100_000);
            capture.read_from_device_to_deque(&mut bytes)?;
            let frames = bytes.len() / 8;
            if frames == 0 { continue; }
            let mut block = Vec::with_capacity(frames);
            for _ in 0..frames {
                let mut l = [0u8; 4]; let mut r = [0u8; 4];
                for b in &mut l { *b = bytes.pop_front().unwrap_or(0); }
                for b in &mut r { *b = bytes.pop_front().unwrap_or(0); }
                block.push([f32::from_le_bytes(l), f32::from_le_bytes(r)]);
            }
            match tx.try_send(block) {
                Ok(()) | Err(TrySendError::Full(_)) => {},
                Err(TrySendError::Disconnected(_)) => break,
            }
        }
        Ok(())
    })();
    let _ = client.stop_stream();
    result
}
