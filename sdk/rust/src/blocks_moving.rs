//! What goes along with a finger, or with how far somebody scrolled, said beforehand: the app does it on every frame, and asks nobody.
use super::*;

/// Dragged across: how far is a number under this name, below 0 to the left. Let go, it rests at the nearest of the stops.
///
/// ```ignore
/// row.drag(across("emma", [stop(0, "Keep Emma"), stop(-1, "Remove Emma").press(send("DELETE", "/wanted/emma", Value::Null))]).of_size())
///     .follow(follow! { translate_x: along("emma").of_size() })
/// ```
pub fn across(name: impl Into<String>, stops: impl Into<Vec<Stop>>) -> Drag {
    Drag { x: Some(dragged(name, stops)), y: None }
}

/// Dragged up and down: above where it was, the number is below 0. See [`across`].
pub fn down(name: impl Into<String>, stops: impl Into<Vec<Stop>>) -> Drag {
    Drag { y: Some(dragged(name, stops)), x: None }
}

fn dragged(name: impl Into<String>, stops: impl Into<Vec<Stop>>) -> Dragged {
    Dragged { name: name.into(), stops: Some(stops.into()).filter(|stops| !stops.is_empty()), min: None, max: None, of_size: None, jump: None }
}

/// Where what is dragged comes to rest, and what it is to go there: whoever does not drag has a button of that name.
pub fn stop(at: impl Into<f64>, label: impl Into<String>) -> Stop {
    Stop { at: at.into(), label: Some(label.into()).filter(|label: &String| !label.is_empty()), press: None }
}

impl Stop {
    /// Done once it rests there. Where it is refused, the block goes back to where it was.
    pub fn press(self, press: impl Into<Press>) -> Stop {
        Stop { press: Some(press.into()), ..self }
    }
}

impl Drag {
    fn each(mut self, change: impl Fn(&mut Dragged)) -> Drag {
        self.x.iter_mut().chain(&mut self.y).for_each(change);
        self
    }
    /// Counted in the block's own width or height, and not in points: 1 is all of it.
    pub fn of_size(self) -> Drag {
        self.each(|way| way.of_size = Some(true))
    }
    /// It goes to where the finger is, as on a chart, and does not move by as much as the finger does.
    pub fn jump(self) -> Drag {
        self.each(|way| way.jump = Some(true))
    }
    /// No further than this, where there are no stops to say it.
    pub fn within(self, min: impl Into<f64>, max: impl Into<f64>) -> Drag {
        let (min, max) = (min.into(), max.into());
        self.each(|way| (way.min, way.max) = (Some(min), Some(max)))
    }
}

/// For [`follow!`]: the number of that name itself. A block that is dragged stays under the finger with it.
pub fn along(name: impl Into<String>) -> Followed {
    Followed { chosen: name.into(), from: None, to: None, of_size: None }
}

/// For [`follow!`]: where the number of that name is one of `from`, the word is what stands there in `to`; straight between them, and held at
/// both ends.
pub fn between<const N: usize>(name: impl Into<String>, from: [impl Into<f64>; N], to: [impl Into<f64>; N]) -> Followed {
    Followed { from: Some(from.map(Into::into).into()), to: Some(to.map(Into::into).into()), ..along(name) }
}

impl Followed {
    /// `translate_x` and `translate_y` count the block's own width or height, and not points: 1 is all of it.
    pub fn of_size(self) -> Followed {
        Followed { of_size: Some(true), ..self }
    }
}
