//! UI language: English or Russian (strict — no mixing).

use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ru,
    Ja,
}

impl Lang {
    pub fn as_code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ru => "ru",
            Lang::Ja => "ja",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "en" | "eng" | "english" => Some(Lang::En),
            "ru" | "rus" | "russian" | "рус" => Some(Lang::Ru),
            "ja" | "jp" | "jpn" | "japanese" | "日本語" => Some(Lang::Ja),
            _ => None,
        }
    }

    pub fn combo_index(self) -> usize {
        match self {
            Lang::Ru => 0,
            Lang::En => 1,
            Lang::Ja => 2,
        }
    }

    pub fn from_combo_index(i: isize) -> Option<Self> {
        match i {
            0 => Some(Lang::Ru),
            1 => Some(Lang::En),
            2 => Some(Lang::Ja),
            _ => None,
        }
    }
}

#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

pub fn detect_system_lang() -> Lang {
    let langid = unsafe { GetUserDefaultUILanguage() };
    let primary = langid & 0x3FF;
    // LANG_RUSSIAN = 0x19
    if primary == 0x11 {
        Lang::Ja
    } else if primary == 0x19 {
        Lang::Ru
    } else {
        Lang::En
    }
}

fn config_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    let mut p = PathBuf::from(base);
    p.push("PowerSettingsExplorer");
    Some(p)
}

pub fn load_saved_lang() -> Option<Lang> {
    let mut path = config_dir()?;
    path.push("lang.txt");
    if let Ok(s) = fs::read_to_string(&path) {
        return Lang::from_code(&s);
    }
    // Migration from previous app folder name.
    let base = std::env::var_os("LOCALAPPDATA")?;
    let legacy = PathBuf::from(base)
        .join("PowerSettingsVisibility")
        .join("lang.txt");
    let s = fs::read_to_string(legacy).ok()?;
    Lang::from_code(&s)
}

pub fn save_lang(lang: Lang) {
    let Some(dir) = config_dir() else {
        return;
    };
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("lang.txt");
    let _ = fs::write(path, lang.as_code());
}

pub fn initial_lang() -> Lang {
    load_saved_lang().unwrap_or_else(detect_system_lang)
}

pub struct UiText {
    pub window_title: &'static str,
    pub root_label: &'static str,
    pub loading: &'static str,
    pub pick_setting: &'static str,
    pub list_loaded: &'static str,
    pub vis_label: &'static str,
    pub vis_on: &'static str,
    pub vis_off: &'static str,
    pub vis_auto: &'static str,
    pub lang_label: &'static str,
    pub error_title: &'static str,
    pub registry_read_fail: &'static str,
    pub registry_write_fail: &'static str,
    pub richedit_fail: &'static str,
    pub elevate_fail: &'static str,
    pub elevate_caption: &'static str,
    pub section_purpose: &'static str,
    pub section_behavior: &'static str,
    pub section_practice: &'static str,
    pub section_in_group: &'static str,
    pub section_in_list: &'static str,
    pub section_where: &'static str,
    pub section_visibility: &'static str,
    pub no_catalog_body: &'static str,
    pub root_body: &'static str,
    pub group_fallback_hint: &'static str,
    pub group_body_fmt: &'static str, // {hint}, {count}
    pub unknown_item_body: &'static str,
    pub power_setting_fallback: &'static str,
    pub preset_label: &'static str,
    pub preset_apply: &'static str,
    pub preset_save: &'static str,
    pub preset_load: &'static str,
    pub preset_builtin_all_auto: &'static str,
    pub preset_builtin_catalog_on: &'static str,
    pub preset_builtin_essential: &'static str,
    pub preset_builtin_enthusiast: &'static str,
    pub preset_confirm: &'static str, // {count}
    pub preset_result: &'static str,   // {changed}, {errors}
    pub preset_save_title: &'static str,
    pub preset_load_title: &'static str,
    pub preset_filter: &'static str,
    pub preset_saved: &'static str,
    pub search_placeholder: &'static str,
    pub search_clear: &'static str,
    pub filter_all: &'static str,
    pub filter_on: &'static str,
    pub filter_off: &'static str,
    pub filter_auto: &'static str,
    pub filter_catalog: &'static str,
    pub expand_all: &'static str,
    pub collapse_all: &'static str,
    pub refresh_btn: &'static str,
    pub open_power_btn: &'static str,
    pub copy_guid_btn: &'static str,
    pub meta_group: &'static str,
    pub meta_guid: &'static str,
    pub meta_attrs: &'static str,
    pub meta_attrs_default: &'static str,
    pub meta_overview: &'static str, // {groups}, {settings}
    pub status_summary: &'static str, // {groups}, {settings}, {on}, {off}, {auto}
    pub status_filtered: &'static str, // {shown}, {total}
    pub status_changed: &'static str, // {name}, {mode}
    pub status_copied: &'static str, // {guid}
    pub status_refreshed: &'static str,
    pub no_matches: &'static str,
}

pub fn ui(lang: Lang) -> &'static UiText {
    match lang {
        Lang::Ru => &UI_RU,
        Lang::En => &UI_EN,
        Lang::Ja => &UI_JA,
    }
}

static UI_RU: UiText = UiText {
    window_title: "Power Settings Explorer",
    root_label: "Параметры электропитания",
    loading: "Загрузка списка…",
    pick_setting: "Выберите параметр слева",
    list_loaded: "Список загружен из реестра Windows.\n\n\
Выберите пункт слева — справа появятся описание блоками и селектор видимости (Вкл / Выкл / Авто).",
    vis_label: "Показ в доп. параметрах:",
    vis_on: "Вкл",
    vis_off: "Выкл",
    vis_auto: "Авто",
    lang_label: "Язык:",
    error_title: "Ошибка",
    registry_read_fail: "Не удалось прочитать параметры из реестра (код {code}).\nЗапустите программу от имени администратора.",
    registry_write_fail: "Не удалось записать в реестр (код {code}).\nНужен запуск от администратора.",
    richedit_fail: "Не удалось загрузить riched20.dll (Rich Edit).",
    elevate_fail: "Для изменения видимости параметров нужны права администратора.\n\
Подтвердите запрос UAC или запустите программу «От имени администратора».",
    elevate_caption: "Power Settings Explorer",
    section_purpose: "Назначение",
    section_behavior: "Поведение",
    section_practice: "На практике",
    section_in_group: "В этом разделе",
    section_in_list: "В этом списке",
    section_where: "Где задать «От сети» / «От батареи»",
    section_visibility: "Видимость",
    no_catalog_body: "Что это за параметр\n\
У этого параметра пока нет подробного описания в каталоге программы.\n\n\
Как управлять видимостью\n\
Вы всё равно можете переключить его режим выше — «Вкл», «Выкл» или «Авто». \
Изменяется только показ пункта в окне дополнительных параметров Windows, а не его числовое значение.\n\n\
Совет\n\
Если нужно узнать, за что отвечает пункт, скопируйте его GUID кнопкой справа от названия и поищите по нему в документации.",
    root_body: "О программе\n\
Слева показаны реальные разделы и параметры из реестра Windows. Здесь можно быстро включить скрытые настройки или убрать лишние из окна «Дополнительные параметры электропитания».\n\n\
Как пользоваться\n\
Откройте любой раздел в дереве и выберите нужный параметр. Справа появится его описание, а над ним — переключатель видимости: «Вкл», «Выкл» или «Авто».\n\n\
Что означают режимы\n\
• Вкл — параметр всегда отображается в Windows.\n\
• Выкл — параметр скрыт, но сама настройка остаётся рабочей.\n\
• Авто — стандартное поведение Windows (удаляется значение Attributes).\n\n\
После изменений\n\
Нажмите «Электропитание» на верхней панели и заново откройте окно дополнительных параметров схемы — изменения появятся сразу.",
    group_fallback_hint: "Группа системных параметров электропитания Windows.",
    group_body_fmt: "О разделе\n\
{hint}\n\n\
Содержимое\n\
В этом разделе найдено параметров: {count}. Раскройте его в дереве слева и выберите любой пункт — справа появится подробное описание.\n\n\
Важно\n\
Переключатель видимости «Вкл / Выкл / Авто» работает только для отдельных параметров внутри раздела, но не для всей группы сразу. Для массовых изменений используйте пресеты сверху.",
    unknown_item_body: "О пункте\n\
Этот элемент дерева нельзя настроить напрямую. Раскройте его или выберите конкретный параметр внутри раздела.",
    power_setting_fallback: "Параметр электропитания",
    preset_label: "Пресет:",
    preset_apply: "Применить",
    preset_save: "Сохранить…",
    preset_load: "Загрузить…",
    preset_builtin_all_auto: "Как Windows (Авто везде)",
    preset_builtin_catalog_on: "Документированные (вкл.)",
    preset_builtin_essential: "Базовые разделы",
    preset_builtin_enthusiast: "Энтузиаст",
    preset_confirm: "Будет пересчитана видимость для {count} параметров в дереве.\n\
Перед массовым изменением рекомендуется точка восстановления.\n\n\
Продолжить?",
    preset_result: "Готово.\nИзменено: {changed}.\nБез изменений: {skipped}.\nОшибок записи: {errors}.",
    preset_save_title: "Сохранить пресет",
    preset_load_title: "Загрузить пресет",
    preset_filter: "Пресеты (*.preset)",
    preset_saved: "Пресет сохранён.",
    search_placeholder: "Поиск параметров или GUID… (Ctrl+F)",
    search_clear: "✕",
    filter_all: "Все",
    filter_on: "Только Вкл",
    filter_off: "Только Выкл",
    filter_auto: "Только Авто",
    filter_catalog: "С описанием",
    expand_all: "Развернуть",
    collapse_all: "Свернуть",
    refresh_btn: "Обновить",
    open_power_btn: "Электропитание",
    copy_guid_btn: "Копировать GUID",
    meta_group: "Раздел",
    meta_guid: "GUID",
    meta_attrs: "Attributes",
    meta_attrs_default: "нет (по умолчанию)",
    meta_overview: "Разделов: {groups}  •  Параметров: {settings}",
    status_summary: "Разделов: {groups}  •  Параметров: {settings}  •  Вкл: {on}  •  Выкл: {off}  •  Авто: {auto}",
    status_filtered: "Найдено: {shown} из {total}",
    status_changed: "«{name}» → {mode}",
    status_copied: "GUID скопирован: {guid}",
    status_refreshed: "Список обновлён из реестра",
    no_matches: "Нет совпадений по текущему фильтру или запросу.\n\nПопробуйте изменить строку поиска или выбрать фильтр «Все».",
};

static UI_EN: UiText = UiText {
    window_title: "Power Settings Explorer",
    root_label: "Power options",
    loading: "Loading list…",
    pick_setting: "Select a setting on the left",
    list_loaded: "The list was loaded from the Windows registry.\n\n\
Select an item on the left — a sectioned description and the visibility selector (On / Off / Auto) appear on the right.",
    vis_label: "Show in advanced settings:",
    vis_on: "On",
    vis_off: "Off",
    vis_auto: "Auto",
    lang_label: "Language:",
    error_title: "Error",
    registry_read_fail: "Failed to read power settings from the registry (code {code}).\nRun the program as administrator.",
    registry_write_fail: "Failed to write to the registry (code {code}).\nAdministrator rights are required.",
    richedit_fail: "Failed to load riched20.dll (Rich Edit).",
    elevate_fail: "Administrator rights are required to change setting visibility.\n\
Approve the UAC prompt or run the program as administrator.",
    elevate_caption: "Power Settings Explorer",
    section_purpose: "Purpose",
    section_behavior: "Behavior",
    section_practice: "In practice",
    section_in_group: "In this section",
    section_in_list: "In this list",
    section_where: "Where to set On battery / Plugged in",
    section_visibility: "Visibility",
    no_catalog_body: "What this setting is\n\
We don't have a curated description for this GUID in the built-in catalog yet.\n\n\
Visibility\n\
You can still toggle it between On, Off, and Auto above. Only its visibility in Windows Advanced power settings changes — its actual AC/DC values are never touched.\n\n\
Tip\n\
Use \"Copy GUID\" above if you'd like to look up technical documentation for this setting.",
    root_body: "What this app does\n\
The tree on the left lists real power sections and settings straight from your Windows registry. You can reveal hidden tuning options or declutter the Advanced power settings dialog.\n\n\
How to use\n\
Expand any section on the left and click a setting. Its description appears here, and the On / Off / Auto buttons right above let you change visibility in a single click.\n\n\
Visibility modes\n\
• On — always show the setting in Windows.\n\
• Off — hide it from the dialog without changing its value.\n\
• Auto — restore Windows default behavior (removes Attributes).\n\n\
Seeing your changes\n\
Click \"Power Options\" in the top toolbar and reopen the advanced settings window to see the updated list immediately.",
    group_fallback_hint: "A group of system power settings in Windows.",
    group_body_fmt: "About this section\n\
{hint}\n\n\
What's inside\n\
There are {count} settings in this section. Expand it on the left and click any item to read what it does.\n\n\
Good to know\n\
The On / Off / Auto buttons apply to individual settings rather than whole sections. To update many settings at once, use Presets in the top toolbar.",
    unknown_item_body: "この項目について\n\
このツリー項目自体は直接設定できません。展開するか、セクション内の個別設定を選択してください。",
    power_setting_fallback: "Power setting",
    preset_label: "Preset:",
    preset_apply: "Apply",
    preset_save: "Save as…",
    preset_load: "Load…",
    preset_builtin_all_auto: "Windows default (Auto all)",
    preset_builtin_catalog_on: "Documented (show catalog)",
    preset_builtin_essential: "Essentials",
    preset_builtin_enthusiast: "Enthusiast",
    preset_confirm: "Visibility will be updated for {count} settings in the tree.\n\
Consider a restore point before bulk changes.\n\n\
Continue?",
    preset_result: "Done.\nChanged: {changed}.\nUnchanged: {skipped}.\nWrite errors: {errors}.",
    preset_save_title: "Save preset",
    preset_load_title: "Load preset",
    preset_filter: "Presets (*.preset)",
    preset_saved: "Preset saved.",
    search_placeholder: "Search settings or GUID… (Ctrl+F)",
    search_clear: "✕",
    filter_all: "All",
    filter_on: "On only",
    filter_off: "Off only",
    filter_auto: "Auto only",
    filter_catalog: "Documented",
    expand_all: "Expand",
    collapse_all: "Collapse",
    refresh_btn: "Refresh",
    open_power_btn: "Power Options",
    copy_guid_btn: "Copy GUID",
    meta_group: "Section",
    meta_guid: "GUID",
    meta_attrs: "Attributes",
    meta_attrs_default: "none (default)",
    meta_overview: "Sections: {groups}  •  Settings: {settings}",
    status_summary: "Sections: {groups}  •  Settings: {settings}  •  On: {on}  •  Off: {off}  •  Auto: {auto}",
    status_filtered: "Showing: {shown} of {total}",
    status_changed: "\"{name}\" → {mode}",
    status_copied: "GUID copied: {guid}",
    status_refreshed: "Refreshed from registry",
    no_matches: "No settings match the current search or filter.\n\nTry clearing the search box or switching the filter to \"All\".",
};


static UI_JA: UiText = UiText {
    window_title: "電源設定エクスプローラー",
    root_label: "電源オプション",
    loading: "一覧を読み込んでいます…",
    pick_setting: "左側から設定項目を選択してください",
    list_loaded: "Windows レジストリから一覧を読み込みました。\n\n\
左側の項目を選択すると、右側に説明と表示状態（表示／非表示／自動）の選択欄が表示されます。",
    vis_label: "詳細設定への表示:",
    vis_on: "表示",
    vis_off: "非表示",
    vis_auto: "自動",
    lang_label: "言語:",
    error_title: "エラー",
    registry_read_fail: "レジストリから電源設定を読み取れませんでした（コード {code}）。\n管理者として実行してください。",
    registry_write_fail: "レジストリに書き込めませんでした（コード {code}）。\n管理者権限が必要です。",
    richedit_fail: "riched20.dll（Rich Edit）を読み込めませんでした。",
    elevate_fail: "設定項目の表示状態を変更するには管理者権限が必要です。\n\
ユーザー アカウント制御（UAC）の確認を許可するか、管理者として実行してください。",
    elevate_caption: "電源設定エクスプローラー",
    section_purpose: "概要",
    section_behavior: "動作",
    section_practice: "設定時の注意",
    section_in_group: "このセクション",
    section_in_list: "この一覧",
    section_where: "バッテリ駆動／電源接続時の設定場所",
    section_visibility: "表示状態",
    no_catalog_body: "この設定について\n\
この GUID の詳細な説明は、内蔵カタログにまだ登録されていません。\n\n\
表示状態\n\
上のボタンで表示・非表示・自動を切り替えられます。変更されるのは Windows の詳細な電源設定画面での表示状態だけで、電源設定値そのものは変更されません。\n\n\
ヒント\n\
必要に応じて「GUID をコピー」を使い、技術資料を検索してください。",
    root_body: "このアプリについて\n\
左側のツリーには、Windows レジストリから取得した電源設定のセクションと項目が表示されます。通常は隠れている設定を表示したり、詳細な電源設定画面を整理したりできます。\n\n\
使い方\n\
左側のセクションを展開して設定項目を選択してください。ここに説明が表示されます。上部の表示・非表示・自動ボタンで、項目の表示状態を変更できます。\n\n\
表示モード\n\
• 表示 — Windows の画面に項目を表示します。\n• 非表示 — 値は変更せず、画面から項目を隠します。\n• 自動 — Windows の既定動作に戻します（Attributes を削除）。\n\n\
変更の確認\n\
上部の「電源オプション」を開き、詳細な電源設定画面を再表示してください。",
    group_fallback_hint: "Windows のシステム電源設定をまとめたグループです。",
    group_body_fmt: "このセクションについて\n\
{hint}\n\n\
含まれる項目\n\
このセクションには {count} 個の設定があります。左側で展開し、項目を選択すると説明を確認できます。\n\n\
補足\n\
表示・非表示・自動の切り替えは個々の設定に適用され、セクション全体には適用されません。複数の項目をまとめて変更する場合は、上部のプリセットを使用してください。",
    unknown_item_body: "この項目について\n\
このツリー項目自体は直接設定できません。展開するか、セクション内の個別設定を選択してください。",
    power_setting_fallback: "電源設定",
    preset_label: "プリセット:",
    preset_apply: "適用",
    preset_save: "名前を付けて保存…",
    preset_load: "読み込み…",
    preset_builtin_all_auto: "Windows の既定（すべて自動）",
    preset_builtin_catalog_on: "カタログ登録済みを表示",
    preset_builtin_essential: "基本設定",
    preset_builtin_enthusiast: "詳細チューニング",
    preset_confirm: "ツリー内の {count} 個の設定の表示状態を変更します。\n\
一括変更の前に復元ポイントを作成することをおすすめします。\n\n\
続行しますか？",
    preset_result: "完了しました。\n変更: {changed} 件\n変更なし: {skipped} 件\n書き込みエラー: {errors} 件",
    preset_save_title: "プリセットを保存",
    preset_load_title: "プリセットを読み込み",
    preset_filter: "プリセット (*.preset)",
    preset_saved: "プリセットを保存しました。",
    search_placeholder: "設定名または GUID を検索… (Ctrl+F)",
    search_clear: "✕",
    filter_all: "すべて",
    filter_on: "表示のみ",
    filter_off: "非表示のみ",
    filter_auto: "自動のみ",
    filter_catalog: "説明あり",
    expand_all: "すべて展開",
    collapse_all: "すべて折りたたむ",
    refresh_btn: "更新",
    open_power_btn: "電源オプション",
    copy_guid_btn: "GUID をコピー",
    meta_group: "セクション",
    meta_guid: "GUID",
    meta_attrs: "Attributes",
    meta_attrs_default: "なし（既定）",
    meta_overview: "セクション: {groups}  •  設定: {settings}",
    status_summary: "セクション: {groups}  •  設定: {settings}  •  表示: {on}  •  非表示: {off}  •  自動: {auto}",
    status_filtered: "表示中: {shown} / {total}",
    status_changed: "「{name}」→ {mode}",
    status_copied: "GUID をコピーしました: {guid}",
    status_refreshed: "レジストリから一覧を更新しました",
    no_matches: "検索条件またはフィルターに一致する設定はありません。\n\n検索文字列を消すか、フィルターを「すべて」に変更してください。",
};

pub fn is_section_header(lang: Lang, line: &str) -> bool {
    let t = line.trim();
    let u = ui(lang);
    t == u.section_purpose
        || t == u.section_behavior
        || t == u.section_practice
        || t == u.section_in_group
        || t == u.section_in_list
        || t.starts_with(u.section_where)
        || t.starts_with(u.section_visibility)
        || t.starts_with("Видимость")
        || t.starts_with("Visibility")
        || t.starts_with("Где задать")
        || t.starts_with("Where to set")
        || matches!(
            t,
            "О программе"
                | "Как пользоваться"
                | "Что означают режимы"
                | "После изменений"
                | "О разделе"
                | "Содержимое"
                | "Важно"
                | "О пункте"
                | "Что это за параметр"
                | "Как управлять видимостью"
                | "Совет"
                | "What this app does"
                | "How to use"
                | "Visibility modes"
                | "Seeing your changes"
                | "About this section"
                | "What's inside"
                | "Good to know"
                | "About this item"
                | "What this setting is"
                | "Tip"
                | "このアプリについて"
                | "使い方"
                | "表示モード"
                | "変更の確認"
                | "この設定について"
                | "表示状態"
                | "ヒント"
                | "このセクションについて"
                | "含まれる項目"
                | "補足"
                | "この項目について"
        )
}
