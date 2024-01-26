#[derive(Clone)]
pub struct ButtonData<F, G>
where
    F: Fn() + 'static + Copy,
    G: Fn() -> bool + 'static + Copy,
{
    pub text: String,
    pub on_click: F,
    pub disabled: G,
}
