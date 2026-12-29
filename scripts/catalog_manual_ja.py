# Japanese display names for well-known Windows power settings.
# Unknown/OEM names are retained with a Japanese category prefix to avoid
# inventing a potentially misleading translation.
TITLE_JA = {
'AHCI Link Power Management - HIPM/DIPM':'AHCI リンク電源管理（HIPM/DIPM）',
'Maximum Power Level':'最大電力レベル','Harddisk power down timeout':'ハードディスクの電源を切るまでの時間',
'Hard disk burst ignore time':'ディスク負荷変動の無視時間','Secondary NVMe Idle Timeout':'セカンダリ NVMe アイドルタイムアウト',
'Primary NVMe Idle Timeout':'プライマリ NVMe アイドルタイムアウト','AHCI Link Power Management - Adaptive':'AHCI リンク電源管理（適応型）',
'Secondary NVMe Power State Transition Latency Tolerance':'セカンダリ NVMe 電源状態遷移の遅延許容値',
'Primary NVMe Power State Transition Latency Tolerance':'プライマリ NVMe 電源状態遷移の遅延許容値',
'NVMe NOPPME':'NVMe NOPPME','System standby timeout':'システムスリープまでの時間',
'System unattended sleep timeout':'無人状態でのシステムスリープ時間','System FastS4 Support':'システム Fast S4 サポート',
'Allow Away Mode Policy':'Away モードを許可する','Legacy RTC mitigations':'旧式 RTC の問題回避策',
'USB selective suspend setting':'USB セレクティブ サスペンドの設定','Link State Power Management':'リンク状態の電源管理',
'Minimum processor state':'プロセッサの最小の状態','Maximum processor state':'プロセッサの最大の状態',
'Processor performance boost mode':'プロセッサのパフォーマンス向上モード','Processor performance core parking min cores':'プロセッサ パフォーマンス コアの最小数',
'Processor performance core parking max cores':'プロセッサ パフォーマンス コアの最大数','Processor idle disable':'プロセッサのアイドル状態を無効にする',
'Adaptive brightness':'自動輝度調整','Turn off display after':'ディスプレイの電源を切るまでの時間',
'Dimmed display brightness':'暗くしたディスプレイの輝度','Console lock display off timeout':'コンソール ロック時にディスプレイをオフにする時間',
'Video playback quality bias':'ビデオ再生品質の優先設定','When playing video':'ビデオ再生時の動作',
'Power button action':'電源ボタンの動作','Sleep button action':'スリープ ボタンの動作','Lid close action':'カバーを閉じたときの動作',
'Wake timers':'スリープ解除タイマー','Allow hybrid sleep':'ハイブリッド スリープを許可する','Hibernate after':'次の時間が経過後に休止状態にする',
'Sleep after':'次の時間が経過後にスリープする','Allow wake timers':'スリープ解除タイマーを許可する',
'Require a password on wakeup':'スリープ解除時にパスワードを要求する','Critical battery action':'バッテリ切れの動作',
'Low battery level':'低残量バッテリのレベル','Critical battery level':'バッテリ切れのレベル',
'Low battery notification':'低残量バッテリの通知','Low battery action':'低残量バッテリの動作',
'Energy Saver battery threshold':'省エネ機能のバッテリしきい値','Energy Saver policy':'省エネ機能のポリシー',
'Wireless Adapter Settings':'ワイヤレス アダプターの設定','Power Saving Mode':'省電力モード',
'PCI Express':'PCI Express','Processor':'プロセッサ','Display':'ディスプレイ','Battery':'バッテリ','Sleep':'スリープ',
'USB':'USB','Graphics':'グラフィックス','Intel Graphics':'Intel グラフィックス','Multimedia settings':'マルチメディア設定',
'Power buttons and lid':'電源ボタンとカバー','Hard disk':'ハードディスク','Energy Saver':'省エネ機能',
}

def title_ja(en: str, guid: str) -> str:
    s=(en or '').strip()
    if s in TITLE_JA: return TITLE_JA[s]
    # Preserve technical identifiers; translate common terminology without guessing OEM semantics.
    import re
    replacements=[('Power State Transition Latency Tolerance','電源状態遷移の遅延許容値'),('Power State Transition','電源状態遷移'),('Link Power Management','リンク電源管理'),('Idle Timeout','アイドルタイムアウト'),('Idle','アイドル'),('Timeout','タイムアウト'),('Power','電源'),('Processor','プロセッサ'),('Performance','パフォーマンス'),('Display','ディスプレイ'),('Brightness','輝度'),('Battery','バッテリ'),('Sleep','スリープ'),('Hibernate','休止状態'),('USB','USB'),('PCI Express','PCI Express'),('Graphics','グラフィックス'),('Wireless','ワイヤレス'),('Setting','設定'),('Policy','ポリシー'),('Mode','モード'),('Minimum','最小'),('Maximum','最大'),('Enable','有効'),('Disable','無効'),('State','状態'),('Latency','遅延'),('Support','サポート'),('Threshold','しきい値'),('Action','動作'),('After','までの時間'),('Timeout','タイムアウト')]
    for a,b in replacements: s=s.replace(a,b)
    return s if s and any('\u3040' <= c <= '\u30ff' or '\u4e00' <= c <= '\u9fff' for c in s) else f'電源設定（{s or guid[:8]}）'

def body_ja(title: str, en: str, subgroup: str, guid: str) -> str:
    # The catalog's source descriptions are heuristic explanatory text. This Japanese
    # rendering deliberately describes the setting's category and safe interpretation
    # without presenting unverified OEM semantics as fact.
    groups={
      '0012ee47-9041-4b5d-9b77-535fba8b1442':('ストレージの電源管理','ディスクや NVMe/SATA 接続の省電力動作を制御します。アイドル時間やリンク状態に応じて、消費電力と復帰時の応答速度のバランスが変わります。','ストレージの種類（HDD / SATA SSD / NVMe）と用途を確認してから変更してください。頻繁にアクセスするシステムドライブでは、過度な省電力設定により復帰時の遅延が発生する場合があります。'),
      '54533251-82be-4824-96c1-47b60b740d00':('CPU の電源・性能制御','プロセッサの動作状態、性能制御、アイドル状態、コアの駐車などに関係する設定です。値によって消費電力、発熱、応答性、最大性能が変化します。','変更前の値を記録し、温度・クロック・安定性を確認しながら一項目ずつ調整してください。'),
      '2a737441-1930-4402-8d77-b2bebba308a3':('USB デバイスの電源管理','USB デバイスや USB 接続の省電力動作を制御します。省電力を強めると待機時の消費電力を抑えられますが、デバイスの復帰や接続の安定性に影響する場合があります。','キーボード、マウス、オーディオ機器、外付けストレージなどに問題が出た場合は、変更前の設定に戻してください。'),
      '501a4d13-42af-4429-9fd1-a8218c268e20':('PCI Express の電源管理','PCI Express デバイスやリンクの省電力状態を制御します。省電力性とデバイスの復帰遅延・互換性のバランスに関係します。','GPU、NVMe SSD、拡張カードで不安定さや遅延が発生した場合は、既定値に戻して比較してください。'),
      '7516b95f-f776-4464-8c53-06167f40cc99':('画面・映像の電源管理','ディスプレイの輝度や電源オフ、映像表示に関係する電源動作を制御します。','デスクトップとノート PC では適切な値が異なります。画面が暗くなるタイミングやバッテリ駆動時間を確認してください。'),
      'e73a048d-bf27-4f12-9731-8b2076e8891f':('バッテリ管理','バッテリ残量のしきい値、通知、低残量・危険残量時の動作に関係します。','突然の電源断やデータ消失を防ぐため、危険残量時の動作は特に慎重に設定してください。'),
      '238c9fa8-0aad-41ed-83f4-97be242c8f20':('スリープ・休止状態','スリープ、休止状態、復帰タイマーなど、システムの待機と復帰を制御します。','バックグラウンド処理、リモート接続、復帰デバイスとの兼ね合いを確認してください。'),
      '4f971e89-eebd-4455-a8de-9e59040e7347':('電源ボタン・カバーの動作','電源ボタン、スリープボタン、ノート PC のカバー操作に対する動作を指定します。','誤操作によるシャットダウンやスリープを避けるため、実際の利用方法に合わせて設定してください。'),
    }
    sg=(subgroup or '').lower()
    p,b,t=groups.get(sg,('Windows の電源管理','この項目は Windows の電源設定カタログに含まれる設定です。実際の機能や有効範囲は、Windows のバージョン、ハードウェア、デバイス ドライバー、OEM 実装によって異なる場合があります。','GUID と Windows の表示名を確認し、変更前の値を記録してください。意味が確認できない OEM 固有項目は、製造元の資料なしに変更しないでください。'))
    return f'{title}\nWindows 内部名: {en or "（表示名なし）"}\nGUID: {guid}\n\n概要\n{p}\n\n動作\n{b}\n\n設定時の注意\n{t}'
