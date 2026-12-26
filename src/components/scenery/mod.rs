mod black_hole;
mod blossom_tree;
mod contours;
mod noise;
mod paper_waves;

use crate::state::AppState;
use black_hole::BlackHole;
use blossom_tree::BlossomTree;
use contours::Contours;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use paper_waves::PaperWaves;
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const FRAME_INTERVAL: Duration = Duration::from_millis(42);
const PAUSED_INTERVAL: Duration = Duration::from_millis(250);
const LONGEST_STEP: Duration = Duration::from_millis(100);
const MOST_PIXELS: f64 = 1_300_000.0;
const SECONDS_BEFORE_FIRST_FRAME: f64 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenery {
    TopoDrift,
    WhiteSakura,
    EventHorizon,
    PaperTide,
}

impl Scenery {
    fn scene(self) -> Box<dyn Scene> {
        match self {
            Self::TopoDrift => Box::<Contours>::default(),
            Self::WhiteSakura => Box::<BlossomTree>::default(),
            Self::EventHorizon => Box::<BlackHole>::default(),
            Self::PaperTide => Box::<PaperWaves>::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Frame {
    width: usize,
    height: usize,
    scale: f64,
    seconds: f64,
}

impl Frame {
    fn covering(width: i32, height: i32, scale_factor: i32, seconds: f64) -> Self {
        let (width, height) = (f64::from(width.max(1)), f64::from(height.max(1)));
        let affordable = (MOST_PIXELS / (width * height)).sqrt();
        let scale = f64::from(scale_factor).min(affordable);
        Self {
            width: (width * scale).ceil() as usize,
            height: (height * scale).ceil() as usize,
            scale,
            seconds,
        }
    }

    fn has_size_of(&self, other: &Self) -> bool {
        (self.width, self.height) == (other.width, other.height)
    }
}

trait Scene: Send {
    fn size(&self, frame: &Frame) -> (usize, usize) {
        (frame.width, frame.height)
    }

    fn draw(&mut self, frame: &Frame, pixels: &mut [u8]);
}

fn drawn(scene: &mut dyn Scene, frame: &Frame) -> gdk::MemoryTexture {
    let (width, height) = scene.size(frame);
    let mut pixels = vec![0; width * height];
    scene.draw(frame, &mut pixels);
    gdk::MemoryTexture::new(
        width as i32,
        height as i32,
        gdk::MemoryFormat::G8,
        &glib::Bytes::from_owned(pixels),
        width,
    )
}

pub fn scenery_backdrop(state: &AppState) -> gtk::Picture {
    let backdrop = gtk::Picture::builder()
        .can_shrink(true)
        .content_fit(gtk::ContentFit::Cover)
        .hexpand(true)
        .vexpand(true)
        .can_target(false)
        .build();
    let shown = Rc::new(Cell::new(None));
    state.follow_properties(
        &["theme"],
        glib::clone!(
            #[weak]
            backdrop,
            #[strong]
            shown,
            move |state| {
                let scenery = state.theme().scenery();
                if shown.replace(scenery) == scenery {
                    return;
                }
                backdrop.set_paintable(None::<&gdk::Paintable>);
                if let Some(scenery) = scenery {
                    glib::spawn_future_local(animate(
                        backdrop.downgrade(),
                        state.downgrade(),
                        shown.clone(),
                        scenery,
                    ));
                }
            }
        ),
    );
    backdrop
}

async fn animate(
    backdrop: glib::WeakRef<gtk::Picture>,
    state: glib::WeakRef<AppState>,
    shown: Rc<Cell<Option<Scenery>>>,
    scenery: Scenery,
) {
    let mut scene = scenery.scene();
    let mut seconds = SECONDS_BEFORE_FIRST_FRAME;
    let mut last_frame: Option<Frame> = None;
    let mut last_drawn = Instant::now();
    loop {
        let Some(size) = size_once_visible(&backdrop).await else {
            return;
        };
        if shown.get() != Some(scenery) {
            return;
        }
        let started = Instant::now();
        let moving = should_move(&backdrop, &state);
        if moving {
            seconds += (started - last_drawn).min(LONGEST_STEP).as_secs_f64();
        }
        last_drawn = started;

        let frame = Frame::covering(size.0, size.1, size.2, seconds);
        if moving || last_frame.is_none_or(|last| !last.has_size_of(&frame)) {
            let drawing = gio::spawn_blocking(move || {
                let texture = drawn(scene.as_mut(), &frame);
                (scene, texture)
            });
            let Ok((returned, texture)) = drawing.await else {
                return;
            };
            scene = returned;
            last_frame = Some(frame);
            if shown.get() != Some(scenery) {
                return;
            }
            if let Some(backdrop) = backdrop.upgrade() {
                backdrop.set_paintable(Some(&texture));
            }
        }
        let interval = if moving {
            FRAME_INTERVAL
        } else {
            PAUSED_INTERVAL
        };
        glib::timeout_future(interval.saturating_sub(started.elapsed())).await;
    }
}

fn should_move(backdrop: &glib::WeakRef<gtk::Picture>, state: &glib::WeakRef<AppState>) -> bool {
    window_is_active(backdrop)
        && gtk::Settings::default().is_none_or(|settings| settings.is_gtk_enable_animations())
        && state.upgrade().is_none_or(|state| !state.running())
}

fn window_is_active(backdrop: &glib::WeakRef<gtk::Picture>) -> bool {
    backdrop
        .upgrade()
        .and_then(|backdrop| backdrop.root())
        .and_downcast::<gtk::Window>()
        .is_some_and(|window| window.is_active())
}

async fn size_once_visible(backdrop: &glib::WeakRef<gtk::Picture>) -> Option<(i32, i32, i32)> {
    let backdrop = backdrop.upgrade()?;
    gio::GioFuture::new(&backdrop, |backdrop, _, visible| {
        let visible = Cell::new(Some(visible));
        backdrop.add_tick_callback(move |backdrop, _| {
            if backdrop.width() == 0 {
                return glib::ControlFlow::Continue;
            }
            if let Some(visible) = visible.take() {
                visible.resolve((backdrop.width(), backdrop.height(), backdrop.scale_factor()));
            }
            glib::ControlFlow::Break
        });
    })
    .await
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY_SCENERY: [Scenery; 4] = [
        Scenery::TopoDrift,
        Scenery::WhiteSakura,
        Scenery::EventHorizon,
        Scenery::PaperTide,
    ];

    fn pixels(scene: &mut dyn Scene, frame: &Frame) -> Vec<u8> {
        let (width, height) = scene.size(frame);
        let mut pixels = vec![0; width * height];
        scene.draw(frame, &mut pixels);
        pixels
    }

    #[test]
    fn every_scenery_moves_at_any_window_size() {
        for scenery in EVERY_SCENERY {
            let mut scene = scenery.scene();
            for (width, height, scale) in [(1, 1, 1), (360, 900, 1), (801, 603, 2)] {
                let frame = Frame::covering(width, height, scale, 20.0);
                let later = Frame {
                    seconds: 21.0,
                    ..frame
                };
                let first = pixels(scene.as_mut(), &frame);
                let second = pixels(scene.as_mut(), &later);
                assert!(width == 1 || first != second, "{scenery:?} stands still");
            }
        }
    }

    #[test]
    fn frames_stay_affordable_on_large_screens() {
        let frame = Frame::covering(3840, 2160, 2, 0.0);
        assert!((frame.width * frame.height) as f64 <= MOST_PIXELS * 1.01);
        assert!((frame.width as f64 / frame.height as f64 - 16.0 / 9.0).abs() < 0.01);
    }

    #[test]
    #[ignore = "writes images and timings for a person to look at"]
    fn renders_previews() {
        let folder = std::path::PathBuf::from(std::env::var_os("XYLARBLOX_PREVIEWS").unwrap());
        for scenery in EVERY_SCENERY {
            let mut scene = scenery.scene();
            let mut frame = Frame::covering(800, 600, 1, 20.0);
            let started = Instant::now();
            pixels(scene.as_mut(), &frame);
            let first = started.elapsed();
            let started = Instant::now();
            for _ in 0..40 {
                frame.seconds += 0.042;
                pixels(scene.as_mut(), &frame);
            }
            println!(
                "{scenery:?} first {first:?}, then {:?}",
                started.elapsed() / 40
            );
            for shot in 0..3 {
                frame.seconds = 20.0 + f64::from(shot) * 3.0;
                let (width, height) = scene.size(&frame);
                let mut image = format!("P5 {width} {height} 255\n").into_bytes();
                image.extend(pixels(scene.as_mut(), &frame));
                std::fs::write(folder.join(format!("{scenery:?}{shot}.pgm")), image).unwrap();
            }
        }
    }
}
