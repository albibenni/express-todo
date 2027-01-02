use std::ops::Range;

#[derive(Debug, PartialEq)]
pub struct ProjectQuery<'a> {
    pub text: &'a str,
    pub range: Range<usize>,
}

pub fn project_query(title: &str, cursor: usize) -> Option<ProjectQuery<'_>> {
    let before = title.get(..cursor)?;
    let start = before
        .rfind(char::is_whitespace)
        .map_or(0, |i| i + before[i..].chars().next().unwrap().len_utf8());
    let query = before[start..].strip_prefix('#')?;
    if query.contains('#') {
        return None;
    }
    let end = cursor
        + title[cursor..]
            .find(char::is_whitespace)
            .unwrap_or(title.len() - cursor);
    Some(ProjectQuery {
        text: query,
        range: start..end,
    })
}

impl ProjectQuery<'_> {
    pub fn matches(&self, names: &[String]) -> Vec<usize> {
        let query = self.text.to_lowercase();
        names
            .iter()
            .enumerate()
            .filter_map(|(i, name)| name.to_lowercase().contains(&query).then_some(i))
            .collect()
    }

    /// Returns the edited title and UTF-8 byte caret offset used by Slint.
    pub fn accept(&self, title: &str) -> (String, usize) {
        let mut range = self.range.clone();
        if let Some(next) = title[range.end..]
            .chars()
            .next()
            .filter(|c| c.is_whitespace())
        {
            range.end += next.len_utf8();
        } else if range.end == title.len()
            && let Some(previous) = title[..range.start]
                .chars()
                .next_back()
                .filter(|c| c.is_whitespace())
        {
            range.start -= previous.len_utf8();
        }
        let caret = range.start;
        let mut result = title.to_owned();
        result.replace_range(range, "");
        (result, caret)
    }
}
