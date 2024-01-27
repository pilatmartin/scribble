#[derive(Clone)]
pub struct ButtonData<F>
where
    F: Fn(ButtonType) + 'static,
{
    pub text: String,
    pub on_click: F,
    pub disabled: bool,
    pub button_type: ButtonType,
}

#[derive(Clone)]
pub enum ButtonType {
    StartGame,
    WordPick(String),
}
