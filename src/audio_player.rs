use std::io::BufReader;
use std::time::{Duration, Instant};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use crate::file_loader::load_file;

pub struct AudioPlayer {
    sink: Sink,
    stream: OutputStream,
    stream_handle: OutputStreamHandle,
    playing: bool,
    start_time: Option<Instant>,
    duration: Duration,
    played_duration: Duration,
    name: Option<String>,
}

impl AudioPlayer {
    pub fn new() -> AudioPlayer {
        let (_stream, stream_handle) = OutputStream::try_default().unwrap();
        let sink = Sink::try_new(&stream_handle).unwrap();

        Self {
            sink,
            stream: _stream,
            stream_handle,
            playing: false,
            start_time: None,
            duration: Duration::from_secs(0),
            played_duration: Duration::from_secs(0),
            name: None
        }
    }

    pub fn start(&mut self) {
        let (file, name) = load_file();
        let buf_reader = BufReader::new(file.try_clone().unwrap());
        let decoder = Decoder::new(buf_reader).unwrap();
        let duration = decoder.total_duration().unwrap_or(Duration::from_secs(5));
        self.duration = duration;
        self.name = Some(name.clone());

        let sink = &self.sink;
        sink.append(decoder);

        self.playing = true;
        self.start_time = Some(Instant::now());
    }
    pub fn play(&mut self) {
        if !self.playing {
            if self.start_time.is_none() {
                self.start_time = Some(Instant::now());
            }
            self.sink.play();
            self.playing = true;
        }
    }

    pub fn pause(&mut self) {
        if self.playing {
            if let Some(start) = self.start_time.take() {
                self.played_duration += start.elapsed();
            }
            self.sink.pause();
            self.playing = false;
        }
    }

    pub fn duration(&self) -> f32 {
        self.duration.as_secs_f32()
    }

    pub fn current_time(&self) -> f32 {
        if let Some(start) = self.start_time {
            (self.played_duration + start.elapsed()).as_secs_f32()
        } else {
            self.played_duration.as_secs_f32()
        }
    }

    pub fn name(&self) -> &Option<String> {
        &self.name
    }
}