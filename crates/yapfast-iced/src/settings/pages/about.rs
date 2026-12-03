//! About: the build, its updates and project links.

use iced::{
    Element,
    widget::{column, row, text},
};

use super::{AccountEvent, Pref, account_message, pref};
use crate::settings::{Event, Page, build_tint};
use crate::{
    app::Message,
    controls::{Kind, action},
    fonts::BOLD,
    form::{self, switch},
    pictures::Icon,
};

/// About's links.
pub(super) const WEBSITE: &str = "https://github.com/Fawzyy34/DragCord/releases/latest";

pub(super) const GITHUB: &str = "https://github.com/Fawzyy34/DragCord";

pub(super) const ISSUES: &str = "https://github.com/Fawzyy34/DragCord/issues";

impl<'a> Page<'a> {
    pub(in crate::settings) fn about_page(self) -> Element<'a, Message> {
        let settings = self.s;
        let theme = self.cx.look.theme;
        let build = self.cx.build;
        let prefs = &self.cx.layout.prefs;
        let mut channel = row![
            text(build.channel.as_str())
                .size(13)
                .font(BOLD)
                .color(build_tint(theme, build.tone))
        ];
        if !build.details.is_empty() {
            channel = channel.push(
                text(format!(" · {}", build.details))
                    .size(13)
                    .color(theme.muted)
                    .wrapping(text::Wrapping::None),
            );
        }
        let card = form::card(
            theme,
            form::beside(
                column![
                    text(build.headline.as_str())
                        .size(20)
                        .font(BOLD)
                        .color(theme.text)
                        .wrapping(text::Wrapping::None),
                    channel
                ]
                .spacing(4),
                action(
                    theme,
                    if settings.copied {
                        self.tr("Copied", "Copié")
                    } else {
                        self.tr("Copy version", "Copier la version")
                    },
                    Kind::Plain,
                    Some(crate::app::settings(Event::CopyVersion)),
                ),
            ),
        );
        let mut parts = vec![form::title(theme, self.tr("About", "À propos")), card];
        parts.extend(self.updates_part());
        parts.push(
            switch(
                self.tr("Check for updates", "Rechercher les mises à jour"),
                prefs.check_for_updates,
                Some(pref(Pref::CheckUpdates(!prefs.check_for_updates))),
            )
            .description(self.tr(
                "Checks for new versions every 6 hours.",
                "Recherche de nouvelles versions toutes les six heures.",
            ))
            .fresh(self.fresh("check-updates"))
            .view(self.cx.look),
        );
        parts.push(
            switch(
                self.tr(
                    "Include nightly builds",
                    "Inclure les versions de développement",
                ),
                prefs.update_nightlies,
                prefs
                    .check_for_updates
                    .then(|| pref(Pref::Nightlies(!prefs.update_nightlies))),
            )
            .description(self.tr(
                "Get the newest features before release. Expect some bugs.",
                "Essaie les nouveautés avant la sortie stable. Des bugs sont possibles.",
            ))
            .fresh(self.fresh("update-nightlies"))
            .view(self.cx.look),
        );
        let supports_auto =
            crate::updates::shown(self.cx.layout).is_some_and(|shown| shown.can_auto_install);
        parts.push(
            switch(
                self.tr(
                    "Install updates automatically",
                    "Installer automatiquement les mises à jour",
                ),
                prefs.auto_install_updates && supports_auto,
                (supports_auto && prefs.check_for_updates)
                    .then(|| pref(Pref::AutoInstallUpdates(!prefs.auto_install_updates))),
            )
            .description(if supports_auto {
                self.tr("Downloads verified updates and installs them when you quit DragCord.",
                        "Télécharge les mises à jour vérifiées et les installe à la fermeture de DragCord.")
            } else {
                self.tr("Requires an updatable Windows package.", "Disponible avec les distributions Windows compatibles.")
            })
            .view(self.cx.look),
        );
        parts.push(form::heading(theme, self.tr("LINKS", "LIENS")));
        let ink = crate::theme::rgb(theme.text);
        let link = |label, icon, page| -> Element<'a, Message> {
            action(
                theme,
                label,
                Kind::Plain,
                Some(account_message(AccountEvent::Open(page))),
            )
            .icon(self.cx.look.icon(icon, 18, ink))
            .into()
        };
        parts.push(form::buttons([
            link(self.tr("Releases", "Versions"), Icon::Download, WEBSITE),
            link("GitHub", Icon::GitHub, GITHUB),
            link(
                self.tr("Issues", "Problèmes"),
                Icon::CircleInfoFilled,
                ISSUES,
            ),
        ]));
        form::page(parts)
    }
}
