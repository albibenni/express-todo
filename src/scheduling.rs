use chrono::{Datelike, Days, Months, NaiveDate};

#[derive(Default)]
pub struct ScheduleState {
    value: String,
    title: String,
    active: Option<ActiveShortcut>,
}

struct ActiveShortcut {
    token: String,
    date: NaiveDate,
    previous: String,
    owns_schedule: bool,
}

impl ScheduleState {
    pub fn value(&self) -> &str {
        &self.value
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn preview(&self) -> String {
        self.active.as_ref().map_or_else(String::new, |active| {
            format!(
                "{} → {}{}",
                active.token,
                active.date,
                if active.owns_schedule {
                    ""
                } else {
                    " · overridden by Schedule"
                }
            )
        })
    }
    pub fn set_explicit(&mut self, value: String) {
        self.value = value;
        if let Some(active) = &mut self.active {
            active.owns_schedule = false;
        }
    }
    pub fn update_title(&mut self, title: &str, today: NaiveDate) {
        let parsed = parse_shortcut(title, today);
        self.title = parsed.as_ref().map_or(title.trim(), |s| s.title).to_owned();
        if let Some(parsed) = parsed {
            if self
                .active
                .as_ref()
                .is_some_and(|active| active.token == parsed.token)
            {
                return;
            }
            let previous = self
                .active
                .take()
                .filter(|active| active.owns_schedule)
                .map_or_else(|| self.value.clone(), |active| active.previous);
            self.value = parsed.date.to_string();
            self.active = Some(ActiveShortcut {
                token: parsed.token.to_owned(),
                date: parsed.date,
                previous,
                owns_schedule: true,
            });
        } else if let Some(active) = self.active.take()
            && active.owns_schedule
        {
            self.value = active.previous;
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Shortcut<'a> {
    pub title: &'a str,
    pub token: &'a str,
    pub date: NaiveDate,
}

pub fn parse_shortcut(title: &str, today: NaiveDate) -> Option<Shortcut<'_>> {
    let trimmed = title.trim_end();
    let start = trimmed
        .rfind(char::is_whitespace)
        .map_or(0, |i| i + trimmed[i..].chars().next().unwrap().len_utf8());
    let token = &trimmed[start..];
    let (unit, digits) = token.as_bytes().split_last()?;
    if digits.first() == Some(&b'0') || digits.is_empty() || !digits.iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    let amount: u32 = std::str::from_utf8(digits).ok()?.parse().ok()?;
    let date = match unit.to_ascii_lowercase() {
        b'd' => today.checked_add_days(Days::new(u64::from(amount)))?,
        b'w' => today.checked_add_days(Days::new(u64::from(amount) * 7))?,
        b'm' => today.checked_add_months(Months::new(amount))?,
        _ => return None,
    };
    (1..=9999).contains(&date.year()).then_some(Shortcut {
        title: trimmed[..start].trim(),
        token,
        date,
    })
}
