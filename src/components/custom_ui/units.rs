#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Units(pub f64);

impl Units {
    pub fn px(self, amount: f64) -> i32 {
        (amount * self.0).round() as i32
    }

    pub fn css(self, template: &str) -> String {
        let mut css = String::with_capacity(template.len() * 2);
        let mut rest = template;
        while let Some(start) = rest.find(|character: char| character.is_ascii_digit()) {
            css.push_str(&rest[..start]);
            rest = &rest[start..];
            let end = rest
                .find(|character: char| !character.is_ascii_digit() && character != '.')
                .unwrap_or(rest.len());
            let (number, after) = rest.split_at(end);
            let is_scaled = after.starts_with('u')
                && !after[1..].starts_with(|character: char| character.is_ascii_alphanumeric());
            match number.parse::<f64>() {
                Ok(amount) if is_scaled => {
                    css.push_str(&format!("{:.2}px", amount * self.0));
                    rest = &after[1..];
                }
                _ => {
                    css.push_str(number);
                    let word = after
                        .find(|character: char| !character.is_ascii_alphanumeric())
                        .unwrap_or(after.len());
                    css.push_str(&after[..word]);
                    rest = &after[word..];
                }
            }
        }
        css.push_str(rest);
        css
    }
}

#[cfg(test)]
mod tests {
    use super::Units;

    #[test]
    fn scales_only_the_reference_units() {
        assert_eq!(
            Units(2.0).css("a { margin: 1.5u 3px; color: #12u4ff; opacity: 0.5; padding: 2u; }"),
            "a { margin: 3.00px 3px; color: #12u4ff; opacity: 0.5; padding: 4.00px; }"
        );
    }
}
