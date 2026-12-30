<p align="right">
  <a href="../README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <strong>繁體中文</strong> · <a href="README.ja-JP.md">日本語</a> · <a href="README.ko-KR.md">한국어</a>
</p>

<p align="center">
  <img src="../assets/readme/diagrams/bridge-zh-tw.svg" width="100%" alt="GPU Encoder Bridge for OBS 分工示意圖。打機同 OBS 渲染照用獨顯，編碼就交畀你揀嘅 AMD 內顯或者另一張 AMD 顯示卡。">
</p>

**[下載 Windows 安裝程式 →](https://github.com/1728643928/obs-gpu-encoder/releases/download/v0.3.2/GPU-Encoder-Bridge-0.3.2-windows-x64-setup.exe)** · [所有下載項目](https://github.com/1728643928/obs-gpu-encoder/releases) · [文件索引](README.md) · [報告問題](https://github.com/1728643928/obs-gpu-encoder/issues)

**0.3.2** · Windows x64 · OBS Studio 33.x · AMD AMF · GPL-2.0-or-later

**想用邊張顯示卡做編碼？睇住個名揀就得，OBS 照用返你打機嗰張卡做渲染。**

GPU Encoder Bridge 係 Windows 版 OBS 嘅插件。裝咗之後，編碼器清單會列埋顯示卡個名。你可以將直播編碼交畀 AMD 處理器內置嘅顯示核心（內顯），或者另一張 AMD 顯示卡。打機、畫面輸出同 OBS 渲染就照用原本嗰張獨立顯示卡（獨顯）。你唔使改 Windows 嘅顯示卡偏好設定，連條螢幕線都唔使郁。

揀直播平台、調聲、連線，全部都喺 OBS 搞掂。開台同收台照舊喺 OBS 撳掣就得，唔使另外開個程式。

## <img src="../assets/readme/diagrams/channel-01.svg" width="38" alt="01"> 點解會整呢個插件？

<p align="center">
  <img src="../assets/readme/diagrams/choice.svg" width="100%" alt="兩張卡嘅 H.264 選項分開列，睇住個名揀。">
</p>

**部機明明有兩張 AMD 顯示卡，點解喺 OBS 揀 H.264 嗰陣，淨係得一個 AMD 選項？** 最初遇到呢個問題嗰部機，用緊 **Ryzen 7 9700X 內顯同 Radeon RX 9060 XT 獨顯**。當時 OBS 個清單有 **AMD HW H.264 (AVC)**、**AMD HW H.265 (HEVC)** 呢啲選項，揀到編碼格式，但就揀唔到用邊張卡。OBS 33 [內置嘅 AMF 紋理編碼功能](https://github.com/obsproject/obs-studio/blob/33.0.0/plugins/obs-ffmpeg/texture-amf.cpp#L356-L373)會用返 OBS 做渲染嗰張卡。

當時想將直播編碼交畀 9700X 內顯，打機、畫面輸出同 OBS 渲染就繼續用 RX 9060 XT。最好連 Windows 嘅顯示卡設定都唔使改，亦唔使特登駁個螢幕去內顯。**整 GPU Encoder Bridge，就係想畀你分開揀邊張卡做編碼。**

| 同一部機，裝插件前後 | H.264 編碼器選項（簡寫） |
| --- | --- |
| 未裝插件 | 得 **AMD HW H.264 (AVC)** 一項，冇列出顯示卡型號。 |
| 裝咗 GPU Encoder Bridge | **RX 9060 XT — H.264** 同 **Radeon(TM) Graphics — H.264** 分開兩項，揀邊項就用嗰張卡。 |

插件會喺每張 AMD 顯示卡上面逐個格式試編碼。試得成功，嗰個 **顯示卡型號＋編碼格式** 嘅組合先會出現喺清單。你可以放心揀卡，OBS 會照用原本嗰張做渲染。

## <img src="../assets/readme/diagrams/channel-02.svg" width="38" alt="02"> 喺 OBS 入面點揀？

去 **設定 → 輸出 → 進階 → 串流 → 影像編碼器**，搵返你想用嗰張卡，揀個名最後寫住 **AMF Bridge** 嘅選項。

<p align="center">
  <img src="../assets/readme/screenshots/zh-tw/obs-gpu-selection.jpg" width="100%" alt="OBS 編碼器清單。RX 9060 XT 有 AV1、H.264 同 HEVC，Radeon 內顯有 H.264 同 HEVC。圖中揀咗內顯嘅 H.264。">
</p>

睇返上面張截圖，**AMD HW** 開頭嗰幾項係 OBS 內置嘅編碼器。列明顯示卡名、後面寫住 **AMF Bridge** 嗰啲先係插件加嘅。直播平台唔接受嘅格式，喺清單度可能會睇唔到。

<details>
<summary>揀咗內顯之後，有咩可以調？</summary>

<p align="center">
  <img src="../assets/readme/screenshots/zh-tw/obs-encoder-settings.jpg" width="100%" alt="OBS 進階輸出設定。揀咗 Radeon 內顯做 H.264 編碼，用 CBR、6000 Kbps，每 2 秒一個關鍵影格，預設組態揀咗「平衡」。">
</p>

圖中揀咗 Ryzen 7 9700X 內顯。碼率同預設組態只係示範點設定，實際效能要另外測試。呢度用嘅係 OBS 繁體中文介面。想對照英文、簡體中文、日文或者韓文介面，可以喺頁頂揀返相應語言睇截圖。

</details>

## <img src="../assets/readme/diagrams/channel-03.svg" width="38" alt="03"> 開住增強型廣播，點樣揀卡？

<p align="center">
  <a href="validation.md#030-enhanced-broadcasting-gpu-binding"><img src="../assets/readme/diagrams/tracks-zh-tw.svg" width="100%" alt="9700X 內顯本機 H.264 三軌測試 · 1080p60 / 720p30 / 360p20 · 6000 / 2500 / 160 Kbps"></a>
</p>

**先睇吓你用嘅平台支唔支援。** OBS 將呢個模式叫做 **Multitrack Video（多軌視訊）**，喺 Twitch 就叫 **Enhanced Broadcasting（增強型廣播）**。同一場直播，你可以同時送出幾個唔同畫質嘅版本。OBS 33 亦有為 Amazon IVS、Whowatch、PandaTV 同 Dolby OptiView Real-time 提供相關設定。實際用唔用到，要睇平台同你個帳戶。**YouTube 冇用 OBS 呢個模式**，去一般輸出設定揀返有顯示卡名嘅 AMF Bridge 編碼器就得。平台收唔收 H.264／HEVC／AV1，同佢支唔支援多軌視訊係兩回事。就算 OBS 有相關設定，呢個插件都仲未逐個平台實測由 OBS 送出到平台接收嘅成個過程。[睇各個平台嘅支援情況](enhanced-broadcasting.md#platform-scope)

**就算揀編碼器嗰個下拉選單鎖咗，你都可以開住增強型廣播，另外揀卡。** 去 **工具 → GPU Encoder Bridge：增強型廣播**，剔選「強制使用選取的顯示卡，為增強型廣播編碼」，揀好內顯，再撳 **儲存**。每個 OBS 設定檔都會分開記住你嘅選擇。開台嗰陣，OBS 會先同平台協商每條視訊軌嘅設定，之後插件就會將所有直播視訊軌交畀你揀嗰張卡編碼。

獨立錄影照用返你原先揀嘅編碼器同設定。如果你叫 OBS 留低一份增強型廣播嘅串流副本，嗰份副本就會同直播共用編碼器。搵唔到指定嘅卡，或者張卡唔支援平台要求嘅編碼設定，插件就會阻止今次開台，唔會自動轉用第二張卡。[點設定、點運作同有咩限制 →](enhanced-broadcasting.md)

<p align="center">
  <img src="../assets/readme/screenshots/zh-tw/enhanced-gpu-settings.jpg" width="632" alt="OBS 繁體中文介面嘅工具視窗。已經剔選強制用指定顯示卡做增強型廣播編碼，揀咗 AMD Radeon 內顯 GPU 1。">
</p>

## <img src="../assets/readme/diagrams/channel-04.svg" width="38" alt="04"> 用兩張顯示卡實際試過啲咩？

<p align="center">
  <img src="../assets/readme/diagrams/test-zh-tw.svg" width="100%" alt="輸入 300 幀，輸出 300 個封包，3 個關鍵幀。">
</p>

**用 Radeon RX 9060 XT 做渲染 · 用 Ryzen 7 9700X 內顯做 H.264 編碼**

| 測試 | 實際結果 |
| --- | --- |
| 0.2.0 獨立編碼程序（worker）測試 | 1080p60 輸入 300 幀 → 輸出 300 個封包，當中有 3 個關鍵幀。 |
| 之前用 OBS 做嘅本機 RTMP 測試 | 收到大約 47 秒嘅畫面同聲音，兩樣都成功解碼。OBS 全程用 RX 9060 XT 做渲染。 |
| 0.2.0 四語安裝測試 | 四種語言嘅安裝同移除測試都通過咗。路徑無效或者目標檔案用緊，安裝程式都會拒絕安裝。 |

以上測試冇量度打機嘅效能。HEVC 同 AV1 暫時只係試過張卡支唔支援，未好似 H.264 咁喺 OBS 做足成套串流測試。公開直播平台嗰邊收唔收到串流，亦未驗證。[睇完整測試紀錄 →](validation.md)

## <img src="../assets/readme/diagrams/channel-05.svg" width="38" alt="05"> 有咩畀你揀？

<p align="center">
  <img src="../assets/readme/diagrams/controls-zh-tw.svg" width="100%" alt="設定例子 · H.264 / CBR / 6000 Kbps / 2 s">
</p>

- **一次過揀顯示卡同編碼格式。** 每項都會寫明張卡個名，同埋用 H.264、HEVC 定 AV1。插件試編碼成功先會列出嚟，直播平台仲可能再限制可用嘅格式。
- **直接喺 OBS 調編碼設定。** 可以揀 CBR／VBR，調碼率（介面寫「位元率」）同「關鍵影格間隔」。「預設組態」有「速度優先」、「平衡」同「品質優先」畀你揀。
- **揀咗邊張就用邊張。** 如果同一張卡多咗個淨係用嚟做間接顯示嘅虛擬別名，插件會略過佢。部機真係有兩張同型號嘅卡，就會分開列。出錯嗰陣會有提示，唔會擅自換卡或者轉用軟件編碼。
- **五種介面語言。** 插件、EXE 安裝程式同入門指南都有英文、簡體中文、繁體中文、日文同韓文。

## <img src="../assets/readme/diagrams/channel-06.svg" width="38" alt="06"> 由安裝到開台

<p align="center">
  <img src="../assets/readme/diagrams/install-zh-tw.svg" width="100%" alt="閂咗 OBS，揀安裝目錄，揀卡再開台。">
</p>

1. **先閂咗 OBS**，再喺頁頂下載安裝程式。
2. 揀語言同 **OBS 安裝根目錄**。安裝精靈會先去常見位置搵 OBS。你亦可以自己揀路徑，或者掃描所有本機固定磁碟，隨時都可以停。複製檔案之前，安裝精靈會檢查係咪 OBS 33.x x64，同埋所需嘅 DLL 齊唔齊。
3. 開返 OBS，去 **設定 → 輸出 → 進階 → 串流**，揀有你張顯示卡個名嘅 **AMF Bridge** 編碼器。
4. 喺 OBS 設定好直播平台同聲音，照平時咁撳 **開始串流**。

譬如上圖揀嘅就係 **AMD Radeon(TM) Graphics — H.264 [GPU 1 / AMF Bridge]**。GPU 編號跟 DXGI 當時列出顯示卡嘅次序，換過硬件之後記得睇多次有冇揀啱卡。

第一次用，可以先試 H.264、CBR，將「關鍵影格間隔」設做 2 秒，「預設組態」揀「平衡」。碼率就跟返直播平台嘅要求。用 Twitch 增強型廣播嘅話，記得另外去插件嘅[增強型廣播設定](enhanced-broadcasting.md)揀卡。

<details>
<summary>安裝程式點樣搵到 OBS？</summary>

<p align="center">
  <img src="../assets/readme/screenshots/zh-tw/installer-obs-discovery.jpg" width="598" alt="繁體中文安裝程式搵到 OBS 嘅安裝位置，亦有個「掃描所有本機固定磁碟」掣。">
</p>

安裝精靈會列出搵到嘅 OBS 位置。你可以直接揀，亦可以做一次完整掃描，再去下一步檢查 OBS 根目錄。截圖影到嘅係搵 OBS 呢一步，仲未開始安裝。

</details>

<details>
<summary>啲檔案會裝喺邊？完整掃描會掃啲咩？</summary>

揀 OBS 嘅安裝根目錄就得，唔好揀入面放插件嗰個資料夾。安裝程式會將檔案放喺以下位置。

| OBS 根目錄底下嘅位置 | 檔案 |
| --- | --- |
| `obs-plugins/64bit/` | `obs-gpu-encoder.dll` 同 `obs-gpu-encoder-worker.exe` |
| `data/obs-plugins/obs-gpu-encoder/` | 五種語言嘅資源檔、授權聲明同解除安裝程式。 |

掃描嗰陣，安裝程式只會列出本機固定磁碟上面嘅資料夾，唔會讀你啲私人文件嘅內容，亦唔會上傳檔案。開唔到嘅資料夾同重解析點（reparse points）都會跳過。如果 OBS 裝喺網絡磁碟機、可移除式磁碟機，或者一定要經連結先入到嘅磁碟區，就要自己揀路徑。磁碟容量大，掃描可能要耐啲，你隨時都可以叫停。

安裝程式預設會要求系統管理員權限，方便寫入受保護嘅位置。如果你用緊便攜版 OBS，而且有權限寫入嗰個資料夾，可以用 **/CURRENTUSER**。目前個 EXE 仲未有數碼簽署。[睇安裝程式詳情](installer.md)

</details>

<details>
<summary>點樣用 ZIP 手動安裝？之後點移除？</summary>

將 ZIP 入面嘅 **obs-plugins** 同 **data** 資料夾，分別同 OBS 根目錄底下同名嘅資料夾合併。插件嘅 DLL 同 worker 嘅 EXE 要放埋喺同一個資料夾。唔好覆蓋 OBS 本身嘅 DLL。

如果當初用 EXE 安裝，先閂咗 OBS，再去 Windows 嘅「已安裝的應用程式」揀 GPU Encoder Bridge，或者執行 OBS 根目錄底下嘅 **data/obs-plugins/obs-gpu-encoder/uninstall/unins000.exe**。解除安裝程式只會刪除佢記錄低嘅插件檔案，會保留 OBS、設定檔同其他插件。如果當初用 ZIP 手動安裝，就先喺 OBS 揀另一個編碼器，閂咗 OBS 再刪除呢個插件嘅 DLL、worker 同 **data/obs-plugins/obs-gpu-encoder/** 呢個資料夾。

</details>

## <img src="../assets/readme/diagrams/channel-07.svg" width="38" alt="07"> 支援到啲咩？有咩要留意？

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../assets/readme/diagrams/frames.svg">
    <img src="../assets/readme/diagrams/frames.gif" width="100%" alt="NV12 畫面經系統記憶體送去獨立程序，編好嘅封包再傳返 OBS。">
  </picture>
  <br><a href="../assets/readme/diagrams/frames.svg">靜態圖</a>
</p>

| 項目 | 目前支援範圍 |
| --- | --- |
| 平台 | Windows x64，OBS 33 / avcodec 62 / avutil 60 ABI。 |
| 編碼 | AMD AMF，H.264、HEVC 同 AV1 要喺嗰張卡上面試編碼成功先用得。 |
| 影像 | SDR / NV12 / 8-bit。輸入係 HDR 或者 10-bit 就會拒絕編碼。 |
| 其他廠商 | 暫時未支援 Intel QSV 同 NVIDIA NVENC。 |
| 畫面點樣傳送 | 系統記憶體 → 本機編碼程序 → 你揀嘅 AMD 顯示卡。暫時未做到跨顯示卡零複製。 |

插件會喺背景開一個獨立程序（worker），喺入面初始化 AMF，用你指定嗰張卡做編碼，再將編好嘅封包傳返畀 OBS。每一幀畫面都要經系統記憶體傳送，呢一步都要用資源，所以唔保證打機會順咗。其他顯示卡、其他 OBS ABI 版本同公開直播平台都仲要再測試。[架構](architecture.md) · [測試方法](testing.md)

## <img src="../assets/readme/diagrams/channel-08.svg" width="38" alt="08"> 鳴謝同參考來源

<p align="center">
  <img src="../assets/readme/diagrams/stack.svg" width="100%" alt="OBS Studio · FFmpeg · AMD AMF">
</p>

以下係開發期間用過或者參考過嘅開源項目。

| 項目 | 用咗或者參考咗啲咩 |
| --- | --- |
| [OBS Studio](https://github.com/obsproject/obs-studio/tree/33.0.0) | 用咗編碼器 API 同標頭檔，開發嗰陣亦參考過 OBS 點樣用 AMF。OBS 負責渲染、處理聲音同將串流送去直播平台。 |
| [FFmpeg](https://github.com/FFmpeg/FFmpeg/tree/n8.0) | 插件透過 OBS 提供嘅 libavcodec／libavutil DLL，使用 FFmpeg 嘅 AMF 編碼器同 D3D11 硬件裝置管理介面（hardware context API）。 |
| [AMD AMF](https://github.com/GPUOpen-LibrariesAndSDKs/AMF) | 硬件編碼所需嘅執行環境由顯示卡驅動程式提供。揀卡同驗證嘅做法參考咗 AMD 嘅 FFmpeg／AMF 指南。 |
| [Inno Setup](https://github.com/jrsoftware/issrc/tree/is-6_7_3) | 提供 EXE 安裝引擎同標準介面翻譯。簡中檔案原封不動沿用上游版本，譯者係 [Zhenghan Yang / Kira](https://github.com/kira-96/Inno-Setup-Chinese-Simplified-Translation)。繁中訊息沿用 **Enfeng Tsao** 嘅上游譯文，亦保留早期譯者 **Samuel Lee** 嘅署名。呢個項目只改咗安裝程式語言選單顯示嘅名稱。 |
| [Zig](https://github.com/ziglang/zig/tree/0.14.1) 同附帶嘅 LLVM／MinGW 工具鏈 | 提供編譯器、連結器、Windows 標頭檔，同埋程式連結嘅 C／C++ 執行階段元件。 |
| [oil-oil/beautify-github-readme](https://github.com/oil-oil/beautify-github-readme) | README 嘅編排同視覺設計參考咗呢份指南。解釋顯示卡分工嘅 SVG 圖同生成腳本都係為呢個項目整嘅。 |

[睇詳細來源、沿用嘅檔案同授權聲明 →](../THIRD-PARTY.md)

## <img src="../assets/readme/diagrams/channel-09.svg" width="38" alt="09"> 開放源碼，方便大家接手

<p align="center">
  <img src="../assets/readme/diagrams/source.svg" width="100%" alt="GPU Encoder Bridge · GPL-2.0-or-later">
</p>

呢個項目自己寫嘅插件、編碼程序、安裝邏輯、翻譯、測試同發布流程，都採用 **GPL-2.0-or-later** 授權。沿用嘅第三方元件同檔案會保留各自嘅授權條款同聲明。項目冇閉源收費元件，唔使簽貢獻者授權協議（CLA），亦冇遙測或者網上啟用機制。

你可以 Fork 呢個項目、開分支、改源碼，再跟授權條款發布。喺自己嘅 Fork 出 Release，用返自己個儲存庫嘅 GitHub Actions token 就得，唔需要原維護者嘅密鑰或者電腦。要喺原本個儲存庫發布，就要由擁有者批出權限。

[參與開發](../CONTRIBUTING.md) · [維護權限同交接安排](../GOVERNANCE.md) · [喺自己嘅 Fork 發布](releasing.md) · [授權條款](../LICENSE) · [第三方聲明](../THIRD-PARTY.md)

<details>
<summary>點樣由源碼編譯？</summary>

要有 Windows x64、Node.js 22+ 同 Git，唔使裝 Visual Studio 或者用私有 SDK。

~~~powershell
node scripts/check-locales.mjs
node scripts/build.mjs --download-obs --tests
node scripts/build-installer.mjs
node scripts/package.mjs
~~~

如果部機已經裝咗 OBS，可以將 **--download-obs** 換成 **--obs-root "C:\Program Files\obs-studio"**。公開下載嘅工具鏈同源碼都鎖定咗版本，下載時會核對 SHA-256。編譯同打包出嚟嘅檔案會放喺 **dist/** 同 **release/**。呢個過程唔會幫你裝插件，亦唔會改 OBS 設定檔。

</details>

<details>
<summary>想睇源碼同文件，由邊度睇起？</summary>

| 目錄 | 入面有啲咩 |
| --- | --- |
| [src/](../src/README.md) | 點樣接入 OBS 原生 API、AMD 編碼後端、顯示卡篩選同 worker 通訊。 |
| [installer/](../installer/README.md) | EXE 安裝精靈、點樣搵 OBS、檢查安裝位置同五語提示訊息。 |
| [scripts/](../scripts/README.md) | 編譯、翻譯檢查、安裝測試、打包同發布 Release。 |
| [tests/](../tests/README.md) | 用 CPU 跑嘅回歸測試、顯示卡實機測試同鎖定檔案嘅測試工具。 |
| [data/](../data/README.md) | OBS 插件嘅五語資源同翻譯規則。 |
| [docs/](README.md) | 安裝設定、架構、測試方法、驗證紀錄同發布交接。 |
| [.github/](../.github/AUTOMATION.md) | CI 工作流程、發布權限同報告問題嘅範本。 |
| [assets/readme/](../assets/readme/README.md) | 可以編輯嘅五語插圖，同埋唔使額外裝套件嘅生成腳本。 |
| [third-party/](../third-party/README.md) | 執行環境、工具鏈同安裝程式嘅第三方授權原文。 |

想知每個版本改咗啲咩，可以睇 [CHANGELOG.md](../CHANGELOG.md)。編譯同發布用嘅版本號由 [version.json](../version.json) 決定。[.gitattributes](../.gitattributes) 管換行格式，[.gitignore](../.gitignore) 就用嚟排除自動生成嘅檔案。想了解點樣參與、邊個有維護權限、授權條款同用咗邊啲第三方元件，可以睇返上面嘅連結。

</details>
