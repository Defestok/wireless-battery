use windows::Win32::Globalization::GetUserDefaultUILanguage;

pub struct Text {
    pub install: &'static str,
    pub update: &'static str,
    pub about: &'static str,
    pub install_button: &'static str,
    pub update_button: &'static str,
    pub folder_button: &'static str,
    pub working: &'static str,
    pub installed: &'static str,
    pub installed_body: &'static str,
    pub start_now: &'static str,
    pub install_failed: &'static str,
    pub remove: &'static str,
    pub remove_body: &'static str,
    pub remove_button: &'static str,
    pub removed: &'static str,
    pub remove_failed: &'static str,
    pub not_installed: &'static str,
}

static ENGLISH: Text = Text {
    install: "Install Wireless Battery {version}",
    update: "Update Wireless Battery to {version}",
    about: "Folder: {folder}\n\nInstalls for your account only; administrator rights are not needed. A running copy is closed first.",
    install_button: "Install",
    update_button: "Update\nYour settings are kept.",
    folder_button: "Choose another folder",
    working: "One moment…",
    installed: "Wireless Battery is installed",
    installed_body: "You can find it in the Start menu.",
    start_now: "Start Wireless Battery now",
    install_failed: "Wireless Battery could not be installed",
    remove: "Remove Wireless Battery?",
    remove_body: "Folder: {folder}\n\nYour settings and battery history are kept.",
    remove_button: "Remove",
    removed: "Wireless Battery was removed",
    remove_failed: "Wireless Battery could not be removed",
    not_installed: "Wireless Battery is not installed",
};

static TURKISH: Text = Text {
    install: "Wireless Battery {version} kurulumu",
    update: "Wireless Battery {version} sürümüne güncelle",
    about: "Klasör: {folder}\n\nYalnızca senin hesabına kurulur, yönetici izni gerekmez. Açık olan kopya önce kapatılır.",
    install_button: "Kur",
    update_button: "Güncelle\nAyarların korunur.",
    folder_button: "Başka klasör seç",
    working: "Bir saniye…",
    installed: "Wireless Battery kuruldu",
    installed_body: "Başlat menüsünde bulabilirsin.",
    start_now: "Wireless Battery'yi şimdi başlat",
    install_failed: "Wireless Battery kurulamadı",
    remove: "Wireless Battery kaldırılsın mı?",
    remove_body: "Klasör: {folder}\n\nAyarların ve pil geçmişin silinmez.",
    remove_button: "Kaldır",
    removed: "Wireless Battery kaldırıldı",
    remove_failed: "Wireless Battery kaldırılamadı",
    not_installed: "Wireless Battery kurulu değil",
};

static GERMAN: Text = Text {
    install: "Wireless Battery {version} installieren",
    update: "Wireless Battery auf {version} aktualisieren",
    about: "Ordner: {folder}\n\nWird nur für Ihr Konto installiert; Administratorrechte sind nicht nötig. Eine laufende Kopie wird zuerst geschlossen.",
    install_button: "Installieren",
    update_button: "Aktualisieren\nIhre Einstellungen bleiben erhalten.",
    folder_button: "Anderen Ordner wählen",
    working: "Einen Moment…",
    installed: "Wireless Battery ist installiert",
    installed_body: "Sie finden es im Startmenü.",
    start_now: "Wireless Battery jetzt starten",
    install_failed: "Wireless Battery konnte nicht installiert werden",
    remove: "Wireless Battery entfernen?",
    remove_body: "Ordner: {folder}\n\nIhre Einstellungen und der Akkuverlauf bleiben erhalten.",
    remove_button: "Entfernen",
    removed: "Wireless Battery wurde entfernt",
    remove_failed: "Wireless Battery konnte nicht entfernt werden",
    not_installed: "Wireless Battery ist nicht installiert",
};

static SPANISH: Text = Text {
    install: "Instalar Wireless Battery {version}",
    update: "Actualizar Wireless Battery a {version}",
    about: "Carpeta: {folder}\n\nSe instala solo para tu cuenta; no hacen falta permisos de administrador. Si está abierto, se cerrará antes.",
    install_button: "Instalar",
    update_button: "Actualizar\nTus ajustes se conservan.",
    folder_button: "Elegir otra carpeta",
    working: "Un momento…",
    installed: "Wireless Battery está instalado",
    installed_body: "Lo encontrarás en el menú Inicio.",
    start_now: "Iniciar Wireless Battery ahora",
    install_failed: "No se pudo instalar Wireless Battery",
    remove: "¿Quitar Wireless Battery?",
    remove_body: "Carpeta: {folder}\n\nTus ajustes y el historial de batería se conservan.",
    remove_button: "Quitar",
    removed: "Wireless Battery se ha quitado",
    remove_failed: "No se pudo quitar Wireless Battery",
    not_installed: "Wireless Battery no está instalado",
};

/// The same four languages the earlier installer offered, by the Windows display language.
fn for_language(id: u16) -> &'static Text {
    match id & 0x3ff {
        0x1f => &TURKISH,
        0x07 => &GERMAN,
        0x0a => &SPANISH,
        _ => &ENGLISH,
    }
}

pub fn text() -> &'static Text {
    for_language(unsafe { GetUserDefaultUILanguage() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_display_language() {
        assert_eq!(for_language(0x041f).install_button, "Kur");
        assert_eq!(for_language(0x0c07).install_button, "Installieren"); // Austria
        assert_eq!(for_language(0x080a).install_button, "Instalar"); // Mexico
        assert_eq!(for_language(0x0411).install_button, "Install");
    }

    #[test]
    fn every_language_names_the_version_and_folder() {
        for words in [&ENGLISH, &TURKISH, &GERMAN, &SPANISH] {
            assert!(words.install.contains("{version}") && words.update.contains("{version}"));
            assert!(words.about.contains("{folder}") && words.remove_body.contains("{folder}"));
        }
    }
}
