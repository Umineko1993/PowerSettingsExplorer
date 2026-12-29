## [WtekSupport/PowerSettingsExplorer: Power Settings Explorer — show or hide Windows Advanced power settings (EN/RU, Win10/11)](https://github.com/WtekSupport/PowerSettingsExplorer) を日本語化しました

# Power Settings Explorer

[![CI](https://github.com/Umineko1993/PowerSettingsExplorer/actions/workflows/ci.yml/badge.svg)](https://github.com/Umineko1993/PowerSettingsExplorer/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Umineko1993/PowerSettingsExplorer?include_prereleases)](https://github.com/Umineko1993/PowerSettingsExplorer/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Windows 10 / 11** のユーティリティで、
**｢電源オプション｣→｢プランの設定の変更｣→｢詳細な電源設定の変更｣内の項目を表示又は非表示にします**

**Rust**で構築されており、**crates.ioへの依存関係は一切ありません**（`std` 及び Win32 FFI のみ）
**可視性のみに変更**を加えます。AC/DCのタイムアウトやポリシー値には一切影響を与えません

---

## 特長

- Windows レジストリのサブグループと設定のライブツリー
- 日本語/英語/ロシア語のUI - いつでも切り替え可能。選択状態と展開状態は保持されます
- 各セクションの説明(目的/動作/実際の運用/…)
- 表示設定：**On**･**Off**･**自動**
  - **On** — ｢詳細な電源設定｣に表示する
  - **Off** — 非表示 (`POWER_ATTRIBUTE_HIDE`)
  - **自動** — `属性`を削除する (Windowsの既定設定)
- **視認性プリセット** — ツリー全体にプロファイルを一度に適用する (ビルトイン + 保存/読込 `.preset` ファイル)
- 起動時に管理者権限を要求します (UAC)

## ダウンロード

1. [Releases](https://github.com/Umineko1993/PowerSettingsExplorer/releases/latest)を開く
2. `power-settings-explorer.exe`をダウンロード
3. 実行し、UACのプロンプトに｢はい｣を選択して下さい

## 要件

| | |
|---|---|
| OS | Windows 10 / 11 x64 |
| 権限 | 管理者(自動的に表示されます)|
| ビルド | [Rust stable, MSVC toolchain](https://www.rust-lang.org/tools/install) |

##  ソースからビルドする

```PowerShell
git clone https://github.com/Umineko1993/PowerSettingsExplorer.git
cd PowerSettingsExplorer
cargo build --release
```

バイナリ: `target\release\power-settings-explorer.exe`

又は: `.\build.ps1`

UACの権限昇格は、以下を通じて設定されます [`.cargo/config.toml`](.cargo/config.toml)  
(`/MANIFESTUAC:level='requireAdministrator'`). [`app.manifest`](app.manifest) これは参照用コピーです

## 使用方法

1. `.exe` ファイルを実行し、UAC の確認を承認して下さい
2. 左側のツリーからセクションまたは設定を選択して下さい
3. 右側の説明をお読み下さい
4. 設定として、**On/Off/自動**のいずれかを選択して下さい。 - 直ちにレジストリに書き込みます
5. あるいは、**プリセット**を選択して**適用**をクリックすると、ツリー内のす全ての設定の表示状態が更新されます(確認が必要です)。一括適用を行う前に、バックアップスナップショットが `%LOCALAPPDATA%\PowerSettingsExplorer\backups\` に保存されます
6. **｢名前を付けて保存…｣** を選択すると、全ての設定の現在の表示状態が `%LOCALAPPDATA%\PowerSettingsExplorer\presets\` に保存されます。**｢読み込み…｣** を選択すると、ディスク上の `.preset` ファイルが適用されます
7. Windowsの**詳細な電源設定**ダイアログを閉じてから再度開くと、結果を確認出来ます

### 内蔵プリセット

| プリセット | 効果(全ツリー) |
|--------|---------------------|
| Windowsの既定設定 | 全ての設定で**自動** |
| 記録済み | カタログのエントリについては**On**、それ以外は**Off** |
| 基本事項 | **On**:スリープ、ディスプレイ、バッテリー、電源ボタン;名称のないOEM項目は**Off**;その他は**Off** |
| 愛好家 | プロセッサ、ディスク、PCI、USB、スリープ、グラフィックスは**On**;名称の無い項目は**Off**;その他は**Off** |

## 安全

- 一括編集を行う前に、システムの復元ポイントを作成するか、レジストリをエクスポートしておく事をお勧めします
- このアプリは、主に既存の PowerSettings キーの下にある `属性` DWORD の設定や削除を行います
- AC/DCの値は変更されません.

[SECURITY.md](SECURITY.md)を参照してください。

## プロジェクトの構成

```text
src/
  main.rs              平面図＋立面図
  i18n.rs              JP / EN / RU UI 文字列
  power/               スキャン、可視性、バイリンガルカタログ
  win/                 Win32 FFI、UI、レジストリ、powrprof
scripts/              カタログ生成ツール、Gitフック
.github/workflows/     CIとリリース
```

## 寄稿

[CONTRIBUTING.md](CONTRIBUTING.md) をご覧下さい。プルリクエストは大歓迎ですが、**外部クレートを使用しない**というポリシーを遵守して下さい

## ライセンス

[MIT](LICENSE)

---

## In US

**Power Settings Explorer** — a utility for **Windows 10/11**: shows or hides items in
**Power Options → Plan Settings → Change advanced settings**.

- **On / Off / Auto** selector — visibility only; does not include the “Plugged in” / “On battery” values
- **Russian / English** interface, with descriptions organized by sections
- Run as administrator (UAC)
- No dependencies on crates.io

Download: [Releases](https://github.com/Umineko1993/PowerSettingsExplorer/releases/latest) → `power-settings-explorer.exe`
Build: `cargo build --release` → `target\release\power-settings-explorer.exe`

## По-русски

**Power Settings Explorer** — утилита для **Windows 10/11**: показывает или скрывает пункты в  
**Параметры электропитания → Настройка схемы → Изменить дополнительные параметры**.

- Селектор **Вкл / Выкл / Авто** — только видимость, не значения «От сети» / «От батареи»
- Интерфейс **русский / English**, описания по блокам
- Запуск от администратора (UAC)
- Без зависимостей с crates.io

Скачать: [Releases](https://github.com/Umineko1993/PowerSettingsExplorer/releases/latest) → `power-settings-explorer.exe`  
Сборка: `cargo build --release` → `target\release\power-settings-explorer.exe`
