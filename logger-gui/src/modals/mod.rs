pub mod export;
pub mod fonts;
pub mod help;
pub mod theme;

#[derive(Debug, Clone)]
pub enum Modal {
    Help,
    ThemePicker,
    Fonts,
    Export(export::ExportState),
}
