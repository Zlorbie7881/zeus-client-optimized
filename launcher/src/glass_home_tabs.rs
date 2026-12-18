//! Home's glass tabbed panel holds per-instance content and logs.
//! Release notes live on Versions; Home does not render an Overview tab.
use super::*;
use crate::glass_ui::{self as ui, white};
use home_tabs::HomeTab;
use horizon_launcher::packs::Kind as PackKind;
use horizon_theme::glass::ink;

/// The tabbed panel's body is at least this tall (`min-h-[340px]`).
const BODY: f32 = 340.;

impl Launcher {
    /// Zeus architectural underline workbench tabs under Home's Olympus Launch Dashboard.
    pub(super) fn glass_home_tabs(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let accent = self.look.accent;
        let soft = self.look.accent_soft;
        let tabs: Vec<_> = self
            .home_tab_list(cx)
            .into_iter()
            .filter(|(tab, _)| *tab != HomeTab::Overview)
            .collect();
        let open = tabs
            .iter()
            .map(|(tab, _)| *tab)
            .find(|tab| *tab == self.home_tab)
            .unwrap_or(HomeTab::Mods);
        // Icons beside the names only where every tab still has the room for both.
        let icons = self.window_width >= crate::glass_home::SIDE_BY_SIDE + 120.;
        let items: Vec<_> = tabs
            .into_iter()
            .map(|(tab, count)| {
                let (name, icon) = match tab {
                    HomeTab::Overview => (tr("Overview"), "dashboard-square-01"),
                    HomeTab::Mods => (tr("Installed mods"), "puzzle"),
                    HomeTab::Packs => (tr("Resource packs"), "image-01"),
                    HomeTab::Shaders => (tr("Shaders"), "flash"),
                    HomeTab::Worlds => (tr("Worlds"), "earth"),
                    HomeTab::Multiplayer => (tr("Saved servers"), "user-multiple-02"),
                    HomeTab::Screenshots => (tr("Screenshots"), "image-01"),
                    HomeTab::Console => (tr("Log"), "computer-terminal-01"),
                };
                let on = tab == open;
                let ink_of = if on {
                    ui::color(soft)
                } else {
                    white(ink::BODY)
                };
                keyboard(
                    div()
                        .id(SharedString::from(format!("home-tab-{tab:?}")))
                        .relative()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(7.))
                        .h(px(44.))
                        .px(px(12.))
                        .cursor_pointer()
                        .font_family(horizon_theme::glass::FONT)
                        .text_size(px(13.5))
                        .font_weight(if on {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(white(if on { ink::FULL } else { ink::BODY }))
                        .when(on, |d| {
                            d.bg(ui::grad(
                                0.,
                                ui::color(accent).opacity(0.18),
                                gpui::transparent_black(),
                            ))
                        })
                        .when(!on, |d| {
                            d.hover(|s| s.text_color(white(ink::FULL)).bg(white(0.03)))
                        })
                        .children(icons.then(|| ui::icon(icon, 15., ink_of).relative()))
                        .child(div().relative().whitespace_nowrap().child(name))
                        .children(count.filter(|n| *n > 0).map(|n| {
                            ui::tabular(div())
                                .relative()
                                .flex_none()
                                .px(px(6.))
                                .py(px(1.))
                                .rounded(px(4.))
                                .bg(ui::color(if on { accent } else { 0x121c36 }).opacity(
                                    if on { 0.22 } else { 1. },
                                ))
                                .border_1()
                                .border_color(if on {
                                    ui::color(soft).opacity(0.35)
                                } else {
                                    gpui::transparent_black()
                                })
                                .text_size(px(11.5))
                                .text_color(if on {
                                    ui::color(soft)
                                } else {
                                    white(ink::DIM)
                                })
                                .child(n.to_string())
                        }))
                        .when(on, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .bottom_0()
                                    .left(px(8.))
                                    .right(px(8.))
                                    .h(px(2.))
                                    .bg(ui::color(soft))
                                    .shadow(ui::accent_glow(soft, 0.9)),
                            )
                        })
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.home_tab = tab;
                            cx.notify();
                        })),
                    &t,
                )
            })
            .collect();
        let body: Option<AnyElement> = match open {
            HomeTab::Overview => None,
            HomeTab::Mods => Some(self.glass_instance_mods(cx).into_any_element()),
            HomeTab::Worlds => self.glass_worlds(cx).map(IntoElement::into_any_element),
            HomeTab::Multiplayer => self
                .glass_multiplayer(cx)
                .map(IntoElement::into_any_element),
            HomeTab::Packs => self
                .glass_packs(PackKind::Resource, cx)
                .map(IntoElement::into_any_element),
            HomeTab::Shaders => self
                .glass_packs(PackKind::Shader, cx)
                .map(IntoElement::into_any_element),
            HomeTab::Screenshots => Some(
                self.glass_screenshots(cx)
                    .map(IntoElement::into_any_element)
                    .unwrap_or_else(|| empty_tab(tr("No screenshots yet. Press F2 in the game."))),
            ),
            HomeTab::Console => self.glass_console(cx).map(IntoElement::into_any_element),
        };
        div()
            .relative()
            .mt(px(16.))
            .overflow_hidden()
            .rounded(px(14.))
            .bg(ui::grad(180., ui::color(0x0c1326), ui::color(0x080c19)))
            .border_1()
            .border_color(ui::color(0x96bcff).opacity(0.15))
            .shadow(ui::surface_shadow(true))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .w_full()
                    .min_w_0()
                    .gap(px(4.))
                    .px(px(14.))
                    .bg(ui::color(0x060a15))
                    .border_b_1()
                    .border_color(ui::color(0x96bcff).opacity(0.11))
                    .children(items),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .min_h(px(BODY))
                    .p(px(16.))
                    .children(body),
            )
    }
}

/// A release's changes: each section's name and its lines.
pub(super) type Sections = Vec<(String, Vec<String>)>;

/// An empty tab's one line.
fn empty_tab(line: &str) -> AnyElement {
    ui::empty().child(line.to_string()).into_any_element()
}

/// What a release tells a player. A release body that has a `### For players` section is
/// written for them: only that section's bullets show. Any other body is the maintainers' list
/// of changes: it shows as a one-line summary with the list behind "Technical details".
pub(super) enum PatchNotes {
    ForPlayers(Vec<String>),
    Technical(Sections),
}

pub(super) fn patch_notes(body: &str) -> Option<PatchNotes> {
    let mut sections = patch_sections(body);
    if let Some(i) = sections
        .iter()
        .position(|(name, _)| name.eq_ignore_ascii_case("For players"))
    {
        return Some(PatchNotes::ForPlayers(sections.swap_remove(i).1));
    }
    (!sections.is_empty()).then_some(PatchNotes::Technical(sections))
}

/// A release's changes by section ("### New", "### Fixed"), each line without its pull request
/// numbers; the contributors' thanks and what follows the notes are left out.
pub(super) fn patch_sections(body: &str) -> Sections {
    let mut out: Sections = Vec::new();
    for line in body.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix("### ") {
            out.push((name.trim().to_string(), Vec::new()));
        } else if line == "---" || line.starts_with("Your launcher updates itself") {
            break;
        } else if let (Some(item), Some((section, items))) =
            (line.strip_prefix("- "), out.last_mut())
        {
            if section.as_str() != "Contributors" {
                items.push(strip_refs(item));
            }
        }
    }
    out.retain(|(name, items)| name != "Contributors" && !items.is_empty());
    out
}

/// "Fix the picker (#6389, fixes #6342)" → "Fix the picker".
fn strip_refs(item: &str) -> String {
    let mut s = item.trim();
    while let Some(open) = s.rfind(" (") {
        let tail = &s[open..];
        if tail.ends_with(')') && tail.contains('#') {
            s = s[..open].trim_end();
        } else {
            break;
        }
    }
    s.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_notes_win_over_the_technical_list() {
        let body = "Intro.\n\n### For players\n- Mods load faster (#1)\n- Fixed a crash on the title screen\n\n### Fixed\n- Rollup 3: #4, #5 stages (#6)\n\nThanks to @a.";
        match patch_notes(body) {
            Some(PatchNotes::ForPlayers(items)) => assert_eq!(
                items,
                vec!["Mods load faster", "Fixed a crash on the title screen"]
            ),
            _ => panic!("expected the player section"),
        }
    }

    #[test]
    fn a_body_without_player_notes_keeps_its_list_as_technical() {
        let body = "A long intro paragraph.\n\n### Fixed\n- Sync upstream to 7b42678bcd (#2922)\n- Make CI failures readable (#2993)\n\nThanks to @arismoko.\n\n---\nLegal.";
        match patch_notes(body) {
            Some(PatchNotes::Technical(sections)) => {
                assert_eq!(sections.len(), 1);
                assert_eq!(sections[0].1.len(), 2);
            }
            _ => panic!("expected a technical list"),
        }
        assert!(patch_notes("Only an intro.").is_none());
    }

    #[test]
    fn a_release_body_becomes_its_sections_without_refs_or_thanks() {
        let body = "### New\n- Native mods: export a headless engine (#6462)\n\n### Fixed\n- Play with friends: any port (#6363, fixes #6342)\n- Keep (this) aside\n\n### Contributors\nThanks to @a.\n\nYour launcher updates itself. New here?\n\n---\nNot an official Minecraft product.";
        assert_eq!(
            patch_sections(body),
            vec![
                (
                    "New".to_string(),
                    vec!["Native mods: export a headless engine".to_string()]
                ),
                (
                    "Fixed".to_string(),
                    vec![
                        "Play with friends: any port".to_string(),
                        "Keep (this) aside".to_string()
                    ]
                ),
            ]
        );
    }
}
