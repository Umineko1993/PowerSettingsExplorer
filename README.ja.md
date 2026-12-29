# PowerSettingsExplorer（日本語対応版）

Windows の電源設定をレジストリから読み取り、詳細な電源設定画面に表示する項目の可視性を管理する Windows アプリケーションです。

## 日本語対応

- 日本語 UI（メニュー、ボタン、検索、フィルター、ステータス、エラー表示）
- Windows の表示言語が日本語の場合、日本語を初期言語として選択
- 日本語・英語・ロシア語を切り替え可能
- 電源設定カタログ 154 項目に日本語表示名と日本語説明を追加
- 電源設定の GUID、レジストリ値、Windows 内部名は変更しません
- 既存の英語・ロシア語表示を維持

## ビルド

Windows 10/11 x64 と Rust stable（MSVC toolchain）を用意してください。

```powershell
cargo build --release
```

実行ファイルは `target\release\power-settings-explorer.exe` に生成されます。

## 注意事項

このアプリは設定項目の「表示／非表示／自動」を切り替えるツールです。項目の表示状態を変更する操作と、各電源設定の AC/DC 値を変更する操作は異なります。一括変更の前には復元ポイントを作成してください。

カタログ説明は Windows の公開情報と一般的な電源管理動作に基づく参考説明です。OEM 固有項目やドライバー依存項目では、実際の挙動が機種・ドライバー・Windows のバージョンにより異なる場合があります。GUID と Windows 内部名は原文のまま保持しています。

## カタログの再生成

`settings_export.csv` を更新した場合は、リポジトリのルートで次を実行します。

```powershell
python scripts/generate_catalog.py
```

日本語表示名・説明の補助データは `scripts/catalog_manual_ja.py` にあります。
