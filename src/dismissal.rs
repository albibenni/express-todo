/// Only a real active-to-inactive transition dismisses a launched dialog.
/// OAuth deliberately transfers focus to a browser and must survive that change.
#[derive(Default)]
pub struct FocusDismissal {
    focused: bool,
}

impl FocusDismissal {
    pub fn update(&mut self, focused: bool, external_focus_expected: bool) -> bool {
        let lost_focus = self.focused && !focused;
        self.focused = focused;
        lost_focus && !external_focus_expected
    }
}
