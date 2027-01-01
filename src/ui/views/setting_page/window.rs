use iced::widget::{button, column, container, row, text, text_input};
use iced::{Alignment, Element, Font, Theme};

use super::{build_setting_row, toggler_row};
use crate::app::messages::{Message, SettingsMsg};
use crate::core::config::UiConfig;
use crate::ui::theme::color::BaseColors;
use crate::ui::theme::tokens::{spacing, typography};
use crate::ui::theme::{default_button, default_card, default_row_button, default_text_input};

pub fn window_tab<'a>(theme: &Theme, config: &UiConfig, main_font: Font) -> Element<'a, Message> {
    let base_colors = BaseColors::palette(theme);

    // --- CARD 1: LAUNCH GEOMETRY ---
    let default_size_inputs = build_dimension_inputs(
        config.default_width,
        config.default_height,
        main_font,
        base_colors.text_dim,
        |w| Message::Settings(SettingsMsg::DefaultWidthChanged(w)),
        |h| Message::Settings(SettingsMsg::DefaultHeightChanged(h)),
    );

    let default_row = build_setting_row(
        "Default window size",
        "Target dimensions when opening preview without saved geometry",
        default_size_inputs,
        main_font,
        base_colors.text,
        base_colors.text_dim,
    );

    let preset_btn = |label: &'static str, w: u32, h: u32| {
        let is_active = config.default_width == w && config.default_height == h;
        button(text(label).size(typography::CAPTION).font(main_font))
            .on_press(Message::Settings(SettingsMsg::SetWindowPreset {
                width: w,
                height: h,
            }))
            .style(move |t, status| default_row_button(t, status, is_active))
            .padding([spacing::XS, spacing::S])
    };

    let presets_row = row![
        preset_btn("800×600", 800, 600),
        preset_btn("1024×768", 1024, 768),
        preset_btn("1280×720", 1280, 720),
        preset_btn("1440×900", 1440, 900),
    ]
    .spacing(spacing::XS);

    let use_current_btn = button(
        text("Use current window size")
            .size(typography::CAPTION)
            .font(main_font),
    )
    .on_press(Message::Settings(SettingsMsg::UseCurrentWindowSize))
    .style(default_button)
    .padding([spacing::S, spacing::S]);

    let presets_control = column![presets_row, use_current_btn].spacing(spacing::XS);

    let presets_setting_row = build_setting_row(
        "Quick presets & capture",
        "Apply standard desktop aspect ratios or capture active window size",
        presets_control,
        main_font,
        base_colors.text,
        base_colors.text_dim,
    );

    let remember_size_row = toggler_row(
        "Remember window size",
        "Save active window dimensions when closing preview",
        config.remember_window_size,
        |enabled| Message::Settings(SettingsMsg::RememberWindowSizeChanged(enabled)),
        main_font,
        base_colors.text,
        base_colors.text_dim,
    );

    let custom_title_bar_row = toggler_row(
        "Custom title bar",
        "Replace native title bar with a single integrated bar and hide the footer",
        config.custom_title_bar,
        |enabled| Message::Settings(SettingsMsg::CustomTitleBarChanged(enabled)),
        main_font,
        base_colors.text,
        base_colors.text_dim,
    );

    let launch_card = container(
        column![
            text("Default launch geometry")
                .size(typography::CAPTION)
                .font(main_font)
                .style(move |_| iced::widget::text::Style {
                    color: Some(base_colors.text_dim)
                }),
            default_row,
            presets_setting_row,
            remember_size_row,
            custom_title_bar_row,
        ]
        .spacing(spacing::M),
    )
    .padding(spacing::M)
    .style(default_card);

    // --- CARD 2: CONSTRAINTS ---
    let min_size_inputs = build_dimension_inputs(
        config.min_width,
        config.min_height,
        main_font,
        base_colors.text_dim,
        |w| Message::Settings(SettingsMsg::MinWidthChanged(w)),
        |h| Message::Settings(SettingsMsg::MinHeightChanged(h)),
    );

    let min_row = build_setting_row(
        "Minimum window size",
        "Hard floor boundaries preventing UI elements from being clipped",
        min_size_inputs,
        main_font,
        base_colors.text,
        base_colors.text_dim,
    );

    let constraints_card = container(
        column![
            text("Size boundaries & constraints")
                .size(typography::CAPTION)
                .font(main_font)
                .style(move |_| iced::widget::text::Style {
                    color: Some(base_colors.text_dim)
                }),
            min_row,
        ]
        .spacing(spacing::M),
    )
    .padding(spacing::M)
    .style(default_card);


    let quicklook_card = container(
        column![
            text("Quick Look — Image title bar")
                .size(typography::CAPTION)
                .font(main_font)
                .style(move |_| iced::widget::text::Style {
                    color: Some(base_colors.text_dim)
                }),
            toggler_row(
                "Image dimensions",
                "Show image width and height",
                config.quicklook.show_dimensions,
                |enabled| Message::Settings(
                    SettingsMsg::QuickLookDimensionsChanged(enabled)
                ),
                main_font,
                base_colors.text,
                base_colors.text_dim,
            ),
            toggler_row(
                "Aspect ratio",
                "Show image proportions",
                config.quicklook.show_aspect_ratio,
                |enabled| Message::Settings(
                    SettingsMsg::QuickLookAspectRatioChanged(enabled)
                ),
                main_font,
                base_colors.text,
                base_colors.text_dim,
            ),
            toggler_row(
                "Image format",
                "Show JPEG, PNG and other formats",
                config.quicklook.show_format,
                |enabled| Message::Settings(
                    SettingsMsg::QuickLookFormatChanged(enabled)
                ),
                main_font,
                base_colors.text,
                base_colors.text_dim,
            ),
            toggler_row(
                "File size",
                "Show image file size",
                config.quicklook.show_file_size,
                |enabled| Message::Settings(
                    SettingsMsg::QuickLookFileSizeChanged(enabled)
                ),
                main_font,
                base_colors.text,
                base_colors.text_dim,
            ),
            toggler_row(
                "Megapixels",
                "Show total image resolution in MP",
                config.quicklook.show_megapixels,
                |enabled| Message::Settings(
                    SettingsMsg::QuickLookMegapixelsChanged(enabled)
                ),
                main_font,
                base_colors.text,
                base_colors.text_dim,
            ),
            toggler_row(
                "Image information button",
                "Show the info button in the title bar",
                config.quicklook.show_info_button,
                |enabled| Message::Settings(
                    SettingsMsg::QuickLookInfoButtonChanged(enabled)
                ),
                main_font,
                base_colors.text,
                base_colors.text_dim,
            ),
        ]
        .spacing(spacing::M),
    )
    .padding(spacing::M)
    .style(default_card);


    let duration_button = |label: &'static str, ms: u64| {
        let active = config.quicklook.zoom_indicator_duration_ms == ms;

        button(text(label).size(typography::CAPTION).font(main_font))
            .on_press(Message::Settings(
                SettingsMsg::QuickLookZoomDurationChanged(ms)
            ))
            .style(move |t, status| default_row_button(t, status, active))
            .padding([spacing::XS, spacing::S])
    };

    let duration_row = build_setting_row(
        "Zoom indicator duration",
        "Time before the indicator disappears",
        row![
            duration_button("0.5 s", 500),
            duration_button("1 s", 1000),
            duration_button("1.5 s", 1500),
            duration_button("2 s", 2000),
            duration_button("3 s", 3000),
        ].spacing(spacing::XS),
        main_font,
        base_colors.text,
        base_colors.text_dim,
    );

    let quicklook_behavior_card = container(
        column![
            text("Quick Look — Behavior")
                .size(typography::CAPTION)
                .font(main_font)
                .style(move |_| iced::widget::text::Style {
                    color: Some(base_colors.text_dim)
                }),
            toggler_row(
                "File navigation bar",
                "Show file counter and navigation buttons",
                config.quicklook.show_navigation_bar,
                |enabled| Message::Settings(
                    SettingsMsg::QuickLookNavigationBarChanged(enabled)
                ),
                main_font,
                base_colors.text,
                base_colors.text_dim,
            ),
            toggler_row(
                "Arrow key navigation",
                "Navigate images using Left and Right keys",
                config.quicklook.arrow_navigation,
                |enabled| Message::Settings(
                    SettingsMsg::QuickLookArrowNavigationChanged(enabled)
                ),
                main_font,
                base_colors.text,
                base_colors.text_dim,
            ),
            toggler_row(
                "Zoom indicator",
                "Display current image zoom percentage",
                config.quicklook.show_zoom_indicator,
                |enabled| Message::Settings(
                    SettingsMsg::QuickLookZoomIndicatorChanged(enabled)
                ),
                main_font,
                base_colors.text,
                base_colors.text_dim,
            ),
            duration_row,
        ]
        .spacing(spacing::M),
    )
    .padding(spacing::M)
    .style(default_card);

    column![
        launch_card,
        constraints_card,
        quicklook_card,
        quicklook_behavior_card
    ]
        .spacing(spacing::M)
        .into()
}

fn build_dimension_inputs<'a, FW, FH>(
    current_width: u32,
    current_height: u32,
    main_font: Font,
    dim_color: iced::Color,
    on_width_change: FW,
    on_height_change: FH,
) -> Element<'a, Message>
where
    FW: 'static + Fn(u32) -> Message,
    FH: 'static + Fn(u32) -> Message,
{
    let width_str = current_width.to_string();
    let height_str = current_height.to_string();

    let width_input = text_input("Width", &width_str)
        .font(main_font)
        .width(65)
        .on_input(move |input| match input.parse::<u32>() {
            Ok(parsed_val) if parsed_val > 0 => on_width_change(parsed_val),
            _ => Message::None,
        })
        .style(default_text_input);

    let height_input = text_input("Height", &height_str)
        .font(main_font)
        .width(65)
        .on_input(move |input| match input.parse::<u32>() {
            Ok(parsed_val) if parsed_val > 0 => on_height_change(parsed_val),
            _ => Message::None,
        })
        .style(default_text_input);

    row![
        width_input,
        text("×")
            .size(typography::BODY_MD)
            .font(main_font)
            .style(move |_| iced::widget::text::Style {
                color: Some(dim_color)
            }),
        height_input,
        text("px")
            .size(typography::CAPTION)
            .font(main_font)
            .style(move |_| iced::widget::text::Style {
                color: Some(dim_color)
            }),
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center)
    .into()
}
