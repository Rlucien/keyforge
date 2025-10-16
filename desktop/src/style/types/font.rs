
use iced::font::{Family, Stretch, Style, Weight};
use iced::Font;


// font sizes
pub const FONT_SIZE_TITLE: f32 = 20.0;
pub const FONT_SIZE_SUBTITLE: f32 = 18.0;
pub const FONT_SIZE_MENUBAR: f32 = 16.0;
pub const FONT_SIZE_STANDARD: f32 = 16.0;
pub const FONT_SIZE_BODY: f32 = 16.0;
pub const FONT_SIZE_STATUSBAR: f32 = 14.0;

// font family names
pub const FONT_FAMILY_NAME: &str = "LXGW WenKai";
pub const FONT_ICON_NAME: &str = "lucide";


// font family: LXGWWenKai
pub const LXGWWENKAI_BYTES: &[u8] = include_bytes!("../../../assets/fonts/LXGWWenKai-Regular.ttf");
pub const LXGWWENKAI: Font = Font {
    family: Family::Name(FONT_FAMILY_NAME),
    weight: Weight::Normal,
    stretch: Stretch::Normal,
    style: Style::Normal,
};


// font family: LXGWWenKai bold
pub const LXGWWENKAI_BOLD_BYTES: &[u8] = include_bytes!("../../../assets/fonts/LXGWWenKai-Medium.ttf");
pub const LXGWWENKAI_BOLD: Font = Font {
    family: Family::Name(FONT_FAMILY_NAME),
    weight: Weight::Bold,
    stretch: Stretch::Normal,
    style: Style::Normal,
};


// font family: LXGWWenKai light
pub const LXGWWENKAI_LIGHT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/LXGWWenKai-Light.ttf");
pub const LXGWWENKAI_LIGHT: Font = Font {
    family: Family::Name(FONT_FAMILY_NAME),
    weight: Weight::Light,
    stretch: Stretch::Normal,
    style: Style::Normal,
};


// font family: Lucide
pub const FONT_ICON_BYTES: &[u8] = include_bytes!("../../../assets/fonts/Lucide.ttf");
pub const FONT_ICON: Font = Font::with_name(FONT_ICON_NAME);