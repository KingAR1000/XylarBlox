const HUE_GROUPS: usize = 12;
const BYTES_PER_PIXEL: usize = 4;
const LEAST_BRIGHTNESS_OF_A_PICTURE: f32 = 0.02;
const LEAST_SHARE_OF_COLOR: f32 = 0.03;
const PALEST: f32 = 0.22;
const STRONGEST: f32 = 0.55;
const BRIGHTNESS_LEFT_BEHIND_TEXT: f32 = 0.24;
const DARKEST_WALLPAPER: f64 = 0.45;
const BRIGHTEST_WALLPAPER: f64 = 0.85;

#[derive(Debug, Clone, PartialEq)]
pub struct WallpaperLook {
    pub accent: String,
    pub opacity: f64,
}

#[derive(Default, Clone, Copy)]
struct HueGroup {
    weight: f32,
    color: [f32; 3],
}

pub fn look_of(rgba_pixels: &[u8]) -> Option<WallpaperLook> {
    let mut groups = [HueGroup::default(); HUE_GROUPS];
    let mut brightness = 0.0;
    let mut pixels = 0.0;
    for pixel in rgba_pixels.as_chunks::<BYTES_PER_PIXEL>().0 {
        let color = [pixel[0], pixel[1], pixel[2]].map(|channel| f32::from(channel) / 255.0);
        pixels += 1.0;
        brightness += 0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2];
        let weight = strength(color).powi(2);
        if weight > 0.0 {
            let group = &mut groups[(hue(color) * HUE_GROUPS as f32) as usize % HUE_GROUPS];
            group.weight += weight;
            for (sum, channel) in group.color.iter_mut().zip(color) {
                *sum += channel * weight;
            }
        }
    }
    brightness /= pixels;
    if pixels == 0.0 || brightness < LEAST_BRIGHTNESS_OF_A_PICTURE {
        return None;
    }
    let main = groups
        .into_iter()
        .max_by(|one, other| one.weight.total_cmp(&other.weight))
        .filter(|group| group.weight / pixels > LEAST_SHARE_OF_COLOR.powi(2));
    Some(WallpaperLook {
        accent: main.map_or_else(
            || "#f0f0f0".to_owned(),
            |group| readable_accent(group.color.map(|sum| sum / group.weight)),
        ),
        opacity: f64::from(BRIGHTNESS_LEFT_BEHIND_TEXT / brightness)
            .clamp(DARKEST_WALLPAPER, BRIGHTEST_WALLPAPER),
    })
}

fn brightest(color: [f32; 3]) -> f32 {
    color.into_iter().fold(0.0, f32::max)
}

fn strength(color: [f32; 3]) -> f32 {
    brightest(color) - color.into_iter().fold(1.0, f32::min)
}

fn hue(color: [f32; 3]) -> f32 {
    let [red, green, blue] = color;
    let strength = strength(color);
    let sixth = if red >= green && red >= blue {
        ((green - blue) / strength).rem_euclid(6.0)
    } else if green >= blue {
        (blue - red) / strength + 2.0
    } else {
        (red - green) / strength + 4.0
    };
    sixth / 6.0
}

fn readable_accent(color: [f32; 3]) -> String {
    let brightest = brightest(color);
    let saturation = strength(color) / brightest;
    let kept = saturation.clamp(PALEST, STRONGEST) / saturation;
    let [red, green, blue] = color.map(|channel| {
        let paler = 1.0 - (1.0 - channel / brightest) * kept;
        (paler * 255.0).round() as u8
    });
    format!("#{red:02x}{green:02x}{blue:02x}")
}

pub fn css(accent: &str) -> String {
    format!(
        "window, popover, tooltip {{ --wallpaper-accent: {accent}; }}\n{}",
        include_str!("../styles/video_theme.css")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(colors: &[([u8; 3], usize)]) -> Vec<u8> {
        colors
            .iter()
            .flat_map(|([red, green, blue], count)| [*red, *green, *blue, 255].repeat(*count))
            .collect()
    }

    fn channels(accent: &str) -> [u8; 3] {
        [1, 3, 5].map(|start| u8::from_str_radix(&accent[start..start + 2], 16).unwrap())
    }

    #[test]
    fn the_accent_follows_the_main_color_and_stays_light() {
        let look = look_of(&picture(&[([10, 40, 160], 60), ([200, 30, 30], 10)])).unwrap();
        let [red, green, blue] = channels(&look.accent);
        assert_eq!(blue, 255);
        assert!(red < green && red > 100);
    }

    #[test]
    fn a_gray_wallpaper_keeps_the_neutral_look() {
        let look = look_of(&picture(&[([90, 90, 90], 50)])).unwrap();
        assert_eq!(look.accent, "#f0f0f0");
    }

    #[test]
    fn bright_wallpapers_are_dimmed_more_than_dark_ones() {
        let bright = look_of(&picture(&[([240, 235, 230], 50)])).unwrap();
        let dark = look_of(&picture(&[([30, 30, 60], 50)])).unwrap();
        assert!(bright.opacity < dark.opacity);
        assert_eq!(bright.opacity, DARKEST_WALLPAPER);
        assert_eq!(dark.opacity, BRIGHTEST_WALLPAPER);
    }

    #[test]
    fn a_black_first_frame_says_nothing() {
        assert_eq!(look_of(&picture(&[([0, 0, 0], 50)])), None);
        assert_eq!(look_of(&[]), None);
    }
}
