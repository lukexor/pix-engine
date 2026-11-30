use pix_engine::{math, prelude::*};
use rand::RngExt;
use std::{
    fs::File,
    io::{BufReader, Read},
    path::PathBuf,
};

const FRAC_2_PI: f32 = math::FRAC_2_PI as f32;
const PI: f32 = math::PI as f32;
const TWO_PI: f32 = 2.0 * PI;

struct QueueDemo {
    volume: f32,
    frequency: f32,
    sample_rate: f32,
    sample_count: usize,
    samples: Vec<f32>,
    raw_file: PathBuf,
}

impl QueueDemo {
    fn new(raw_file: PathBuf) -> Self {
        Self {
            volume: 0.2,
            frequency: 440.0, // A4 note
            sample_rate: 48_000.0,
            sample_count: 4 * 48_000,
            samples: vec![],
            raw_file,
        }
    }

    fn gen_square_wave(&self) -> Vec<f32> {
        let mut result = Vec::with_capacity(self.sample_count);
        for x in 0..self.sample_count {
            let s = (TWO_PI * self.frequency * x as f32 / self.sample_rate).sin();
            result.push(if s <= 0.0 { -self.volume } else { self.volume });
        }
        result
    }

    fn gen_sine_wave(&self) -> Vec<f32> {
        let mut result = Vec::with_capacity(self.sample_count);
        for x in 0..self.sample_count {
            result
                .push(self.volume * (TWO_PI * self.frequency * x as f32 / self.sample_rate).sin());
        }
        result
    }

    fn gen_triangle_wave(&self) -> Vec<f32> {
        let mut result = Vec::with_capacity(self.sample_count);
        for x in 0..self.sample_count {
            result.push(
                self.volume
                    * FRAC_2_PI
                    * (TWO_PI * self.frequency * x as f32 / self.sample_rate)
                        .sin()
                        .asin(),
            );
        }
        result
    }

    fn gen_saw_wave(&self) -> Vec<f32> {
        let mut result = Vec::with_capacity(self.sample_count);
        for x in 0..self.sample_count {
            result.push(
                self.volume
                    * -FRAC_2_PI
                    * (1.0 / (PI * self.frequency * x as f32 / self.sample_rate).tan()).atan(),
            );
        }
        result
    }

    fn gen_noise(&self) -> Vec<f32> {
        let mut rng = rand::rng();
        let mut result = Vec::with_capacity(self.sample_count);
        for _ in 0..self.sample_count {
            result.push(self.volume * (rng.random_range(0.0..2.0) - 1.0));
        }
        result
    }

    fn play(&mut self, s: &mut PixState, generate: fn(&Self) -> Vec<f32>) -> PixResult<()> {
        s.clear_audio();
        self.samples = generate(self);
        s.enqueue_audio(&self.samples)
    }

    fn play_raw(&mut self, s: &mut PixState) -> PixResult<()> {
        s.clear_audio();
        self.samples.clear();
        let file = File::open(&self.raw_file)?;
        let mut bytes = vec![];
        BufReader::new(file).read_to_end(&mut bytes)?;
        for b in bytes.chunks(4) {
            self.samples.push(f32::from_bits(u32::from_le_bytes(
                b[0..4].try_into().unwrap(),
            )));
        }
        s.enqueue_audio(&self.samples)
    }
}

#[derive(Debug, Copy, Clone)]
enum Wave {
    Sine,
    Square,
    Triangle,
    Saw,
    Noise,
    Raw,
}

impl Wave {
    const fn label(self) -> &'static str {
        match self {
            Self::Sine => "Sine Wave",
            Self::Square => "Square Wave",
            Self::Triangle => "Triangle Wave",
            Self::Saw => "Saw Wave",
            Self::Noise => "Noise",
            Self::Raw => "Raw",
        }
    }
}

impl PixEngine for QueueDemo {
    fn on_start(&mut self, s: &mut PixState) -> PixResult<()> {
        self.sample_rate = s.audio_sample_rate() as f32;
        self.sample_count = 4 * self.sample_rate as usize;
        s.resume_audio();
        Ok(())
    }

    fn on_update(&mut self, s: &mut PixState) -> PixResult<()> {
        s.clear()?;

        let raw_label = format!(
            "Raw: {}",
            self.raw_file
                .file_name()
                .map_or_else(Default::default, |s| s.to_string_lossy())
        );
        let clicked = s.ui(|ctx| {
            let mut clicked = None;
            egui::Window::new("Audio Demo")
                .default_pos([10.0, 10.0])
                .resizable(false)
                .show(ctx, |ui| {
                    ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).text("Volume"));
                    ui.add(egui::Slider::new(&mut self.frequency, 20.0..=1000.0).text("Frequency"));
                    for wave in [
                        Wave::Sine,
                        Wave::Square,
                        Wave::Triangle,
                        Wave::Saw,
                        Wave::Noise,
                    ] {
                        if ui.button(wave.label()).clicked() {
                            clicked = Some(wave);
                        }
                    }
                    if ui.button(&raw_label).clicked() {
                        clicked = Some(Wave::Raw);
                    }
                });
            clicked
        })?;

        match clicked {
            Some(Wave::Sine) => self.play(s, Self::gen_sine_wave)?,
            Some(Wave::Square) => self.play(s, Self::gen_square_wave)?,
            Some(Wave::Triangle) => self.play(s, Self::gen_triangle_wave)?,
            Some(Wave::Saw) => self.play(s, Self::gen_saw_wave)?,
            Some(Wave::Noise) => self.play(s, Self::gen_noise)?,
            Some(Wave::Raw) => self.play_raw(s)?,
            None => (),
        }

        if !self.samples.is_empty() {
            s.stroke(Color::RED);
            let mut py = self.volume as i32;
            for (x, sample_index) in (0..self.sample_count).enumerate() {
                let x = x as i32;
                if x > 800 {
                    break;
                }
                let y = (100.0 * self.samples[sample_index] + self.volume) as i32;
                if x != 0 && (y - py).abs() > self.volume as i32 / 2 {
                    s.line(line_!([10 + x, 400 + y], [10 + x, 400 + py]))?;
                }
                py = y;
                s.point([10 + x, 400 + y])?;
            }
            s.stroke(None);
        }

        Ok(())
    }
}

fn main() -> PixResult<()> {
    let raw_file = match std::env::args().nth(1) {
        Some(s) if !s.is_empty() => PathBuf::from(s),
        _ => PathBuf::from("./audio/melancholy.raw"),
    };
    let mut engine = Engine::builder()
        .dimensions(1024, 768)
        .title("Audio Queue")
        .show_frame_rate()
        .build()?;
    let mut app = QueueDemo::new(raw_file);
    engine.run(&mut app)
}
