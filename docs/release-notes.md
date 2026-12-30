# GPU Encoder Bridge 0.3.3-preview.1

**Windows x64 · OBS Studio 33.x · AMD AMF · SDR / NV12 / 8-bit**

[Stable 0.3.2](https://github.com/1728643928/obs-gpu-encoder/releases/tag/v0.3.2) · [Report an issue](https://github.com/1728643928/obs-gpu-encoder/issues)

## English

**Experimental build for investigating Twitch Enhanced Broadcasting startup.** The reported wait after clicking Start Streaming has not been reproduced. Its cause remains unknown. The two original attempts used different GPUs.

- Skip OBS 33’s normal Simple and Advanced outputs if multitrack setup returns to ordinary streaming. A genuine enhanced plan still requires every video track to use the selected GPU.
- Preserve audio initialization errors and identify failing video tracks. Log initialization, OBS’s start notification, and the first frame and packet for each enhanced encoder.
- Share one I/O deadline per worker request and check pending pipe connections. The 15-second initialization budget applies to one worker request. It does not cap overall stream startup.
- Use OBS timestamps for the five-second encoding delay check, including fractional and divided frame rates. Continued input with no packets now triggers this check. It runs only after frames arrive and also applies to ordinary Bridge encoding.

Local regression tests and simulated failure paths do not establish successful ingest. This build has **no live Twitch or physical dual-GPU validation**. Use a separate OBS test copy. The unsigned EXE and manual ZIP use the same plugin filenames as the stable version.

## 简体中文

**用于排查 Twitch 增强广播启动等待的测试版。** 尚未复现现场现象，根因未定。原先两次测试使用了不同显卡。

- OBS 33 改用普通推流时，插件跳过已知的简单和高级输出。真正的增强广播仍要求所有视频轨使用指定显卡。
- 保留音频初始化错误，标明失败的视频轨，并记录初始化、OBS 启动通知、每轨首帧及首包。
- 同一 worker 请求共用一份读写时间预算，检查挂起的管道连接。15 秒仅适用于单次初始化请求，整次开播可能更久。
- 按 OBS 时间戳判断五秒编码延迟，覆盖分数帧率、分频以及持续送帧却没有出包的情况。此检查在收到视频帧后才生效，普通 Bridge 编码也适用。

本地回归及模拟测试无法验证平台接收。**本版未经真实双显卡或 Twitch 直播验证。** 请使用独立的 OBS 测试副本。未签名 EXE 和手动 ZIP 会写入与稳定版同名的插件文件。

## 繁體中文

**呢個測試版用嚟查 Twitch 增強型廣播點解撳咗「開始串流」之後一直等。** 之前兩次試用咗唔同顯示卡，暫時未重現到，仲未查明原因。

- 如果 OBS 33 轉返做普通串流，插件會略過已知嘅簡易同進階輸出。用增強型廣播嗰陣，每條視訊軌仍然要用你揀嗰張卡。
- 邊條視訊軌初始化唔到，記錄檔會寫明。音訊出錯亦會保留原本嘅訊息。依家仲會記低初始化、OBS 通知已開台、每軌第一格畫面同第一個編碼封包。
- 同一次 worker 請求嘅讀寫共用一個時限，亦會檢查管道連線有冇成功。15 秒只係單次初始化請求嘅時限，成個開台過程可以耐啲。
- 收到畫面之後先按 OBS 時間戳計五秒編碼延遲，處理分數幀率、分頻同一路有畫面但冇封包嘅情況。普通 Bridge 編碼都會用呢個檢查。

**呢版未喺雙顯示卡實機試過，亦未喺 Twitch 開台驗證。** 未簽署嘅 EXE 同手動安裝 ZIP 都會寫入同穩定版同名嘅檔案，請另外用一份 OBS 嚟試。

## 日本語

**Twitch 拡張配信の開始待ちを調査するテスト版です。** 元の 2 回の試行では GPU が異なり、現象は未再現で、原因も未確定です。

OBS 33 が通常配信に戻った際の誤った割り当てを防ぎ、音声の初期化エラーと失敗した映像トラックを確認できるようにしました。開始通知と各トラックの最初のフレーム、パケットを記録します。パイプの接続結果を確認し、初期化の読み書きにはワーカーのリクエストごとに 15 秒の制限を適用します。フレーム到着後の 5 秒の遅延判定は分数フレームレートや分周、パケットが返らない場合にも対応します。

**実機のデュアル GPU と Twitch での配信は未検証です。** 署名のない EXE と手動用 ZIP は安定版と同じファイル名を使います。別のテスト用 OBS 環境でお試しください。

## 한국어

**Twitch 향상된 방송 시작 대기 현상을 조사하기 위한 시험판입니다.** 기존 두 시도에서는 서로 다른 GPU를 사용했습니다. 현상을 재현하지 못했고 원인도 확인되지 않았습니다.

OBS 33이 일반 방송으로 전환할 때 인코더를 잘못 교체하는 문제를 수정했습니다. 오디오 초기화 오류를 보존하고 실패한 비디오 트랙과 시작 알림, 트랙별 첫 프레임 및 첫 패킷을 기록합니다. 파이프 연결 결과를 확인하며 각 워커 초기화 요청의 읽기와 쓰기에 합계 15초의 제한을 적용합니다. 프레임이 들어온 뒤의 5초 지연 검사에는 분수 프레임 속도, 프레임 속도 분할 및 패킷이 돌아오지 않는 경우도 포함됩니다.

**실제 듀얼 GPU 및 Twitch 송출은 검증하지 않았습니다.** 서명되지 않은 EXE와 수동 설치 ZIP은 안정판과 같은 파일 이름을 사용합니다. 별도 OBS 테스트 환경을 이용하세요.
