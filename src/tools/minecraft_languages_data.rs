//! Minecraft 官方语言表与系统语言映射（数据文件，含原生语言名，不参与裸中文检查）。

pub(crate) struct MinecraftLanguage {
    pub(crate) code: &'static str,
    pub(crate) name: &'static str,
    pub(crate) region: Option<&'static str>,
}

pub(crate) const MINECRAFT_LANGUAGES: &[MinecraftLanguage] = &[
    MinecraftLanguage {
        code: "zh_cn",
        name: "简体中文",
        region: Some("中国大陆"),
    },
    MinecraftLanguage {
        code: "zh_tw",
        name: "繁體中文",
        region: Some("台灣"),
    },
    MinecraftLanguage {
        code: "zh_hk",
        name: "繁體中文",
        region: Some("香港特別行政區"),
    },
    MinecraftLanguage {
        code: "en_us",
        name: "English",
        region: Some("United States"),
    },
    MinecraftLanguage {
        code: "en_gb",
        name: "English",
        region: Some("United Kingdom"),
    },
    MinecraftLanguage {
        code: "en_au",
        name: "English",
        region: Some("Australia"),
    },
    MinecraftLanguage {
        code: "en_ca",
        name: "English",
        region: Some("Canada"),
    },
    MinecraftLanguage {
        code: "en_nz",
        name: "English",
        region: Some("New Zealand"),
    },
    MinecraftLanguage {
        code: "ja_jp",
        name: "日本語",
        region: Some("日本"),
    },
    MinecraftLanguage {
        code: "ko_kr",
        name: "한국어",
        region: Some("대한민국"),
    },
    MinecraftLanguage {
        code: "de_de",
        name: "Deutsch",
        region: Some("Deutschland"),
    },
    MinecraftLanguage {
        code: "fr_fr",
        name: "Français",
        region: Some("France"),
    },
    MinecraftLanguage {
        code: "es_es",
        name: "Español",
        region: Some("España"),
    },
    MinecraftLanguage {
        code: "ru_ru",
        name: "Русский",
        region: Some("Россия"),
    },
    MinecraftLanguage {
        code: "pt_br",
        name: "Português",
        region: Some("Brasil"),
    },
    MinecraftLanguage {
        code: "pt_pt",
        name: "Português",
        region: Some("Portugal"),
    },
    MinecraftLanguage {
        code: "it_it",
        name: "Italiano",
        region: Some("Italia"),
    },
    MinecraftLanguage {
        code: "pl_pl",
        name: "Polski",
        region: Some("Polska"),
    },
    MinecraftLanguage {
        code: "tr_tr",
        name: "Türkçe",
        region: Some("Türkiye"),
    },
    MinecraftLanguage {
        code: "uk_ua",
        name: "Українська",
        region: Some("Україна"),
    },
    MinecraftLanguage {
        code: "nl_nl",
        name: "Nederlands",
        region: Some("Nederland"),
    },
    MinecraftLanguage {
        code: "cs_cz",
        name: "Čeština",
        region: Some("Česko"),
    },
    MinecraftLanguage {
        code: "sv_se",
        name: "Svenska",
        region: Some("Sverige"),
    },
    MinecraftLanguage {
        code: "hu_hu",
        name: "Magyar",
        region: Some("Magyarország"),
    },
    MinecraftLanguage {
        code: "ro_ro",
        name: "Română",
        region: Some("România"),
    },
    MinecraftLanguage {
        code: "th_th",
        name: "ไทย",
        region: Some("ประเทศไทย"),
    },
    MinecraftLanguage {
        code: "vi_vn",
        name: "Tiếng Việt",
        region: Some("Việt Nam"),
    },
    MinecraftLanguage {
        code: "id_id",
        name: "Bahasa Indonesia",
        region: Some("Indonesia"),
    },
    MinecraftLanguage {
        code: "ms_my",
        name: "Bahasa Melayu",
        region: Some("Malaysia"),
    },
    MinecraftLanguage {
        code: "hi_in",
        name: "हिंदी",
        region: Some("भारत"),
    },
    MinecraftLanguage {
        code: "ar_sa",
        name: "العربية",
        region: Some("العالم العربي"),
    },
    MinecraftLanguage {
        code: "fa_ir",
        name: "فارسی",
        region: Some("ايران"),
    },
    MinecraftLanguage {
        code: "he_il",
        name: "עברית",
        region: Some("ישראל"),
    },
    MinecraftLanguage {
        code: "af_za",
        name: "Afrikaans",
        region: Some("Suid-Afrika"),
    },
    MinecraftLanguage {
        code: "ast_es",
        name: "Asturianu",
        region: Some("Asturies"),
    },
    MinecraftLanguage {
        code: "az_az",
        name: "Azərbaycanca",
        region: Some("Azərbaycan"),
    },
    MinecraftLanguage {
        code: "ba_ru",
        name: "Башҡортса",
        region: Some("Башҡортостан, Рәсәй"),
    },
    MinecraftLanguage {
        code: "bar",
        name: "Boarisch",
        region: Some("Bayern"),
    },
    MinecraftLanguage {
        code: "be_by",
        name: "Беларуская",
        region: Some("Беларусь"),
    },
    MinecraftLanguage {
        code: "be_latn",
        name: "Biełaruskaja",
        region: Some("Biełaruś"),
    },
    MinecraftLanguage {
        code: "bg_bg",
        name: "Български",
        region: Some("България"),
    },
    MinecraftLanguage {
        code: "br_fr",
        name: "Brezhoneg",
        region: Some("Breizh"),
    },
    MinecraftLanguage {
        code: "brb",
        name: "Braobans",
        region: Some("Braobant"),
    },
    MinecraftLanguage {
        code: "bs_ba",
        name: "Bosanski",
        region: Some("Bosna i Hercegovina"),
    },
    MinecraftLanguage {
        code: "ca_es",
        name: "Català",
        region: Some("Catalunya"),
    },
    MinecraftLanguage {
        code: "cbk_zam",
        name: "Chavacano de Zamboanga",
        region: Some("Filipinas"),
    },
    MinecraftLanguage {
        code: "cv_cu",
        name: "Чӑвашла",
        region: Some("Чӑваш Ен, Раҫҫей"),
    },
    MinecraftLanguage {
        code: "cy_gb",
        name: "Cymraeg",
        region: Some("Cymru"),
    },
    MinecraftLanguage {
        code: "da_dk",
        name: "Dansk",
        region: Some("Danmark"),
    },
    MinecraftLanguage {
        code: "de_at",
        name: "Deitsch",
        region: Some("Österreich"),
    },
    MinecraftLanguage {
        code: "de_ch",
        name: "Schwiizerdütsch",
        region: Some("Schwiiz"),
    },
    MinecraftLanguage {
        code: "el_gr",
        name: "Ελληνικά",
        region: Some("Ελλάδα"),
    },
    MinecraftLanguage {
        code: "en_pt",
        name: "Pirate Speak",
        region: Some("The Seven Seas"),
    },
    MinecraftLanguage {
        code: "en_ud",
        name: "ɥsᴉꞁᵷuƎ",
        region: Some("uʍoᗡ ǝpᴉsd∩"),
    },
    MinecraftLanguage {
        code: "enp",
        name: "Anglish",
        region: Some("Oned Riches"),
    },
    MinecraftLanguage {
        code: "enws",
        name: "Shakespearean English",
        region: Some("Kingdom of England"),
    },
    MinecraftLanguage {
        code: "eo_uy",
        name: "Esperanto",
        region: Some("Esperantujo"),
    },
    MinecraftLanguage {
        code: "es_ar",
        name: "Español",
        region: Some("Argentina"),
    },
    MinecraftLanguage {
        code: "es_cl",
        name: "Español",
        region: Some("Chile"),
    },
    MinecraftLanguage {
        code: "es_ec",
        name: "Español",
        region: Some("Ecuador"),
    },
    MinecraftLanguage {
        code: "es_mx",
        name: "Español",
        region: Some("México"),
    },
    MinecraftLanguage {
        code: "es_uy",
        name: "Español",
        region: Some("Uruguay"),
    },
    MinecraftLanguage {
        code: "es_ve",
        name: "Español",
        region: Some("Venezuela"),
    },
    MinecraftLanguage {
        code: "esan",
        name: "Andalûh",
        region: Some("Andaluçía"),
    },
    MinecraftLanguage {
        code: "et_ee",
        name: "Eesti keel",
        region: Some("Eesti"),
    },
    MinecraftLanguage {
        code: "eu_es",
        name: "Euskara",
        region: Some("Euskal Herria"),
    },
    MinecraftLanguage {
        code: "fi_fi",
        name: "Suomi",
        region: Some("Suomi"),
    },
    MinecraftLanguage {
        code: "fil_ph",
        name: "Filipino",
        region: Some("Pilipinas"),
    },
    MinecraftLanguage {
        code: "fo_fo",
        name: "Føroyskt",
        region: Some("Føroyar"),
    },
    MinecraftLanguage {
        code: "fr_ca",
        name: "Français",
        region: Some("Canada"),
    },
    MinecraftLanguage {
        code: "fr_ch",
        name: "Français",
        region: Some("Suisse"),
    },
    MinecraftLanguage {
        code: "fra_de",
        name: "Fränggisch",
        region: Some("Franggn"),
    },
    MinecraftLanguage {
        code: "fur_it",
        name: "Furlan",
        region: Some("Friûl"),
    },
    MinecraftLanguage {
        code: "fy_nl",
        name: "Frysk",
        region: Some("Fryslân"),
    },
    MinecraftLanguage {
        code: "ga_ie",
        name: "Gaeilge",
        region: Some("Éire"),
    },
    MinecraftLanguage {
        code: "gd_gb",
        name: "Gàidhlig",
        region: Some("Alba"),
    },
    MinecraftLanguage {
        code: "gl_es",
        name: "Galego",
        region: Some("Galicia / Galiza"),
    },
    MinecraftLanguage {
        code: "go_fr",
        name: "Galo",
        region: Some("Bertègn"),
    },
    MinecraftLanguage {
        code: "got_de",
        name: "𐌲𐌿𐍄𐍂𐌰𐌶𐌳𐌰",
        region: Some("𐌲𐌿𐍄𐌸𐌹𐌿𐌳𐌰"),
    },
    MinecraftLanguage {
        code: "hal_ua",
        name: "Галицка",
        region: Some("Галичина, Вкраїна"),
    },
    MinecraftLanguage {
        code: "haw_us",
        name: "ʻŌlelo Hawaiʻi",
        region: Some("Hawaiʻi"),
    },
    MinecraftLanguage {
        code: "hn_no",
        name: "Høgnorsk",
        region: Some("Norig"),
    },
    MinecraftLanguage {
        code: "hr_hr",
        name: "Hrvatski",
        region: Some("Hrvatska"),
    },
    MinecraftLanguage {
        code: "hy_am",
        name: "Հայերեն",
        region: Some("Հայաստան"),
    },
    MinecraftLanguage {
        code: "ig_ng",
        name: "Igbo",
        region: Some("Naigeria"),
    },
    MinecraftLanguage {
        code: "io_en",
        name: "Ido",
        region: Some("Idia"),
    },
    MinecraftLanguage {
        code: "is_is",
        name: "Íslenska",
        region: Some("Ísland"),
    },
    MinecraftLanguage {
        code: "isv",
        name: "Medžuslovjansky",
        region: Some("Slovjanščina"),
    },
    MinecraftLanguage {
        code: "jbo_en",
        name: "la .lojban.",
        region: Some("la jbogu'e"),
    },
    MinecraftLanguage {
        code: "jv_id",
        name: "Basa Jawa",
        region: Some("Jawa, Indhonésiyah"),
    },
    MinecraftLanguage {
        code: "ka_ge",
        name: "ქართული",
        region: Some("საქართველო"),
    },
    MinecraftLanguage {
        code: "kk_kz",
        name: "Қазақша",
        region: Some("Қазақстан"),
    },
    MinecraftLanguage {
        code: "kn_in",
        name: "ಕನ್ನಡ",
        region: Some("ಭಾರತ"),
    },
    MinecraftLanguage {
        code: "ksh",
        name: "Kölsch/Ripoarisch",
        region: Some("Rhingland"),
    },
    MinecraftLanguage {
        code: "kw_gb",
        name: "Kernewek",
        region: Some("Kernow"),
    },
    MinecraftLanguage {
        code: "ky_kg",
        name: "Кыргызча",
        region: Some("Кыргызстан"),
    },
    MinecraftLanguage {
        code: "la_la",
        name: "Lingua Latina",
        region: Some("Latium"),
    },
    MinecraftLanguage {
        code: "lb_lu",
        name: "Lëtzebuergesch",
        region: Some("Lëtzebuerg"),
    },
    MinecraftLanguage {
        code: "li_li",
        name: "Limburgs",
        region: Some("Limburg"),
    },
    MinecraftLanguage {
        code: "lmo",
        name: "Lombard",
        region: Some("Lombardia"),
    },
    MinecraftLanguage {
        code: "lo_la",
        name: "ລາວ",
        region: Some("ປະເທດລາວ"),
    },
    MinecraftLanguage {
        code: "lol_us",
        name: "LOLCAT",
        region: Some("Kingdom of Cats"),
    },
    MinecraftLanguage {
        code: "lt_lt",
        name: "Lietuvių",
        region: Some("Lietuva"),
    },
    MinecraftLanguage {
        code: "lv_lv",
        name: "Latviešu",
        region: Some("Latvija"),
    },
    MinecraftLanguage {
        code: "lzh",
        name: "文言",
        region: Some("華夏"),
    },
    MinecraftLanguage {
        code: "mk_mk",
        name: "Македонски",
        region: Some("Северна Македонија"),
    },
    MinecraftLanguage {
        code: "mn_mn",
        name: "Монгол",
        region: Some("Монгол Улс"),
    },
    MinecraftLanguage {
        code: "mt_mt",
        name: "Malti",
        region: Some("Malta"),
    },
    MinecraftLanguage {
        code: "nah",
        name: "Mēxikatlahtōlli",
        region: Some("Mēxiko"),
    },
    MinecraftLanguage {
        code: "nds_de",
        name: "Plattdüütsch",
        region: Some("Düütschland"),
    },
    MinecraftLanguage {
        code: "nl_be",
        name: "Vlaams",
        region: Some("België"),
    },
    MinecraftLanguage {
        code: "nn_no",
        name: "Norsk nynorsk",
        region: Some("Noreg"),
    },
    MinecraftLanguage {
        code: "no_no",
        name: "Norsk bokmål",
        region: Some("Norge"),
    },
    MinecraftLanguage {
        code: "oc_fr",
        name: "Occitan",
        region: Some("Occitània"),
    },
    MinecraftLanguage {
        code: "ovd",
        name: "Övdalska",
        region: Some("Swerre"),
    },
    MinecraftLanguage {
        code: "pls",
        name: "Ngiiwà",
        region: Some("Ndanìꞌngà"),
    },
    MinecraftLanguage {
        code: "qcb_es",
        name: "Cántabru/Montañés",
        region: Some("Cantabria"),
    },
    MinecraftLanguage {
        code: "qid",
        name: "Bhs. Indonesia edjaän lama",
        region: Some("Indonesia tempo doeloe"),
    },
    MinecraftLanguage {
        code: "qya_aa",
        name: "Quenya",
        region: Some("Arda"),
    },
    MinecraftLanguage {
        code: "rpr",
        name: "Русскій дореформенный",
        region: Some("Россійская имперія"),
    },
    MinecraftLanguage {
        code: "ry_ua",
        name: "Руснацькый",
        region: Some("Пудкарпатя, Украина"),
    },
    MinecraftLanguage {
        code: "sah_sah",
        name: "Сахалыы",
        region: Some("Cаха Сирэ"),
    },
    MinecraftLanguage {
        code: "se_no",
        name: "Davvisámegiella",
        region: Some("Sápmi"),
    },
    MinecraftLanguage {
        code: "sk_sk",
        name: "Slovenčina",
        region: Some("Slovensko"),
    },
    MinecraftLanguage {
        code: "sl_si",
        name: "Slovenščina",
        region: Some("Slovenija"),
    },
    MinecraftLanguage {
        code: "so_so",
        name: "Soomaali",
        region: Some("Soomaaliya"),
    },
    MinecraftLanguage {
        code: "sq_al",
        name: "Shqip",
        region: Some("Shqipëri"),
    },
    MinecraftLanguage {
        code: "sr_cs",
        name: "Srpski",
        region: Some("Srbija"),
    },
    MinecraftLanguage {
        code: "sr_sp",
        name: "Српски",
        region: Some("Србија"),
    },
    MinecraftLanguage {
        code: "sxu",
        name: "Säggs’sch",
        region: Some("Saggsn"),
    },
    MinecraftLanguage {
        code: "szl",
        name: "Ślōnski",
        region: Some("Gōrny Ślōnsk"),
    },
    MinecraftLanguage {
        code: "ta_in",
        name: "தமிழ்",
        region: Some("இந்தியா"),
    },
    MinecraftLanguage {
        code: "tl_ph",
        name: "Tagalog",
        region: Some("Pilipinas"),
    },
    MinecraftLanguage {
        code: "tlh_aa",
        name: "tlhIngan Hol",
        region: Some("tlhIngan wo'"),
    },
    MinecraftLanguage {
        code: "tok",
        name: "toki pona",
        region: Some("kulupu pona"),
    },
    MinecraftLanguage {
        code: "tt_ru",
        name: "Татарча",
        region: Some("Татарстан, Рәсәй"),
    },
    MinecraftLanguage {
        code: "tzo_mx",
        name: "Bats'i k'op",
        region: Some("Jobel"),
    },
    MinecraftLanguage {
        code: "uz_uz",
        name: "Özbekça",
        region: Some("Özbekiston"),
    },
    MinecraftLanguage {
        code: "val_es",
        name: "Català (Valencià)",
        region: Some("País Valencià"),
    },
    MinecraftLanguage {
        code: "vec_it",
        name: "Vèneto",
        region: Some("Veneto"),
    },
    MinecraftLanguage {
        code: "vp_vl",
        name: "Viossa",
        region: Some("Vilant"),
    },
    MinecraftLanguage {
        code: "vro",
        name: "Võro",
        region: Some("Eesti"),
    },
    MinecraftLanguage {
        code: "yi_de",
        name: "ייִדיש",
        region: Some("אשכנזיש יידן"),
    },
    MinecraftLanguage {
        code: "yo_ng",
        name: "Yorùbá",
        region: Some("Nàìjíríà"),
    },
    MinecraftLanguage {
        code: "zlm_arab",
        name: "بهاس ملايو",
        region: Some("مليسيا"),
    },
];

const LANGUAGE_PREFERENCE: &[(&str, &str)] = &[
    ("ar", "ar_sa"),
    ("de", "de_de"),
    ("en", "en_us"),
    ("es", "es_es"),
    ("fr", "fr_fr"),
    ("in", "id_id"),
    ("he", "he_il"),
    ("ja", "ja_jp"),
    ("ko", "ko_kr"),
    ("nb", "no_no"),
    ("nl", "nl_nl"),
    ("no", "no_no"),
    ("pl", "pl_pl"),
    ("pt", "pt_br"),
    ("ru", "ru_ru"),
    ("sr", "sr_sp"),
    ("tr", "tr_tr"),
    ("uk", "uk_ua"),
    ("zh", "zh_cn"),
];

pub(crate) fn minecraft_language_label(code: &str) -> String {
    let Some(lang) = MINECRAFT_LANGUAGES.iter().find(|lang| lang.code == code) else {
        return code.to_string();
    };
    match lang.region {
        Some(region) => format!("{} ({region})", lang.name),
        None => lang.name.to_string(),
    }
}

fn has_code(code: &str) -> bool {
    MINECRAFT_LANGUAGES.iter().any(|lang| lang.code == code)
}

pub(crate) fn resolve_minecraft_language(tag: &str) -> Option<String> {
    let normalized = tag.trim().to_lowercase().replace('-', "_");
    if normalized.is_empty() {
        return None;
    }
    if normalized == "es_419" {
        return Some("es_mx".into());
    }
    let parts: Vec<&str> = normalized.split('_').collect();
    let lang = *parts.first()?;
    let script = parts
        .iter()
        .copied()
        .find(|part| matches!(*part, "hans" | "hant" | "latn" | "cyrl"));
    let region = parts
        .iter()
        .copied()
        .skip(1)
        .find(|part| part.len() == 2 && part.bytes().all(|b| b.is_ascii_alphabetic()))
        .unwrap_or_default();
    if lang == "zh" {
        if script == Some("hant") || matches!(region, "tw" | "hk" | "mo") {
            return Some(
                if matches!(region, "hk" | "mo") {
                    "zh_hk"
                } else {
                    "zh_tw"
                }
                .into(),
            );
        }
        return Some("zh_cn".into());
    }
    if lang == "sr" {
        if script == Some("latn") {
            return Some("sr_cs".into());
        }
        if script == Some("cyrl") {
            return Some("sr_sp".into());
        }
    }
    if has_code(&normalized) {
        return Some(normalized);
    }
    if !region.is_empty() {
        let with_region = format!("{lang}_{region}");
        if has_code(&with_region) {
            return Some(with_region);
        }
    }
    if has_code(lang) {
        return Some(lang.into());
    }
    if let Some((_, preferred)) = LANGUAGE_PREFERENCE.iter().find(|(code, _)| *code == lang) {
        return Some((*preferred).into());
    }
    MINECRAFT_LANGUAGES
        .iter()
        .find(|entry| entry.code.starts_with(&format!("{lang}_")))
        .map(|entry| entry.code.to_string())
}

#[cfg(windows)]
pub(crate) fn system_locale() -> Option<String> {
    use windows::Win32::Globalization::GetUserDefaultLocaleName;
    let mut buffer = [0u16; 85];
    let len = unsafe { GetUserDefaultLocaleName(&mut buffer) };
    (len > 1).then(|| String::from_utf16_lossy(&buffer[..(len as usize - 1)]))
}

#[cfg(not(windows))]
pub(crate) fn system_locale() -> Option<String> {
    std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LC_MESSAGES"))
        .or_else(|_| std::env::var("LANG"))
        .ok()
}

pub(crate) fn detect_system_language() -> String {
    system_locale()
        .as_deref()
        .and_then(resolve_minecraft_language)
        .unwrap_or_else(|| "en_us".into())
}

/// 旧配置 auto_zh_CN / auto 迁移到系统语言；非法值回退系统语言。
pub(crate) fn normalize_game_language(value: &str) -> String {
    let code = value.trim().replace('-', "_").to_lowercase();
    if code.is_empty() || matches!(code.as_str(), "auto" | "auto_zh_cn") {
        return detect_system_language();
    }
    if code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        code
    } else {
        detect_system_language()
    }
}
