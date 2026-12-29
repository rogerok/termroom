pub(crate) enum Slide {
    Title,
    Teletype,
    Crt,
}

pub(crate) const SLIDES: &[Slide] = &[Slide::Title, Slide::Teletype, Slide::Crt];

pub(crate) const SLIDE_COUNT: usize = SLIDES.len();
