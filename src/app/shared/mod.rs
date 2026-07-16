
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    /// Main application screen.
    #[default]
    Home,
    /// Application settings.
    Settings,
    /// Help and key bindings.
    Help,
}
