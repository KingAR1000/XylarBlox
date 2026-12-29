use gtk::cairo;
use gtk::prelude::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

const MOST_SAMPLES: usize = 40;
const WIDTH: i32 = 84;
const HEIGHT: i32 = 42;
const LINE_WIDTH: f64 = 1.6;

#[derive(Clone)]
pub struct SpeedGraph {
    pub area: gtk::DrawingArea,
    samples: Rc<RefCell<VecDeque<f64>>>,
}

pub fn speed_graph(color: (f64, f64, f64)) -> SpeedGraph {
    let samples: Rc<RefCell<VecDeque<f64>>> = Rc::default();
    let area = gtk::DrawingArea::builder()
        .content_width(WIDTH)
        .content_height(HEIGHT)
        .valign(gtk::Align::Center)
        .build();
    area.set_draw_func({
        let samples = samples.clone();
        move |_, context, width, height| {
            let _ = draw(
                context,
                &samples.borrow(),
                f64::from(width),
                f64::from(height),
                color,
            );
        }
    });
    SpeedGraph { area, samples }
}

impl SpeedGraph {
    pub fn add(&self, sample: f64) {
        let mut samples = self.samples.borrow_mut();
        if samples.len() == MOST_SAMPLES {
            samples.pop_front();
        }
        samples.push_back(sample);
        self.area.queue_draw();
    }

    pub fn clear(&self) {
        self.samples.borrow_mut().clear();
        self.area.queue_draw();
    }
}

fn draw(
    context: &cairo::Context,
    samples: &VecDeque<f64>,
    width: f64,
    height: f64,
    (red, green, blue): (f64, f64, f64),
) -> Result<(), cairo::Error> {
    let highest = samples.iter().copied().fold(0.0, f64::max);
    if samples.len() < 2 || highest <= 0.0 {
        return Ok(());
    }
    let step = width / (samples.len() - 1) as f64;
    let drawable = height - LINE_WIDTH;
    for (position, sample) in samples.iter().enumerate() {
        context.line_to(
            position as f64 * step,
            LINE_WIDTH / 2.0 + drawable * (1.0 - sample / highest),
        );
    }
    let line = context.copy_path()?;
    context.line_to(width, height);
    context.line_to(0.0, height);
    context.close_path();
    let fade = cairo::LinearGradient::new(0.0, 0.0, 0.0, height);
    fade.add_color_stop_rgba(0.0, red, green, blue, 0.45);
    fade.add_color_stop_rgba(1.0, red, green, blue, 0.0);
    context.set_source(&fade)?;
    context.fill()?;
    context.append_path(&line);
    context.set_source_rgb(red, green, blue);
    context.set_line_width(LINE_WIDTH);
    context.stroke()
}
