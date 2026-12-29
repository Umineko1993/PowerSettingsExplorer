# 日本語翻訳メモ

- `src/i18n.rs`: 日本語 UI、言語コード `ja`、Windows UI 言語 ID `0x11` の検出。
- `src/power/catalog.rs`: 154 件の電源設定に日本語表示名・説明を追加（生成ファイル）。
- `src/power/catalog_subgroups.rs`: 電源設定カテゴリ名と説明を日本語化。
- `src/win/ui/mod.rs`: 言語選択欄と個別エラー表示を日本語対応。
- `scripts/catalog_manual_ja.py`: カタログ生成時に使う日本語名称・説明テンプレート。
- `scripts/generate_catalog.py`: 日本語フィールドも再生成するよう更新。

名称の意味が特定できない OEM 固有項目は、誤訳を避けるため原文を識別子として残す場合があります。説明も機種依存の挙動を断定せず、一般的なカテゴリ説明と注意事項を表示します。
