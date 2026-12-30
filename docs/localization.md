# README languages and interface terminology

The project has five getting-started guides. English is the main README. The two Chinese links are **简体中文** and **繁體中文**. Keep the existing paths so bookmarks and links from older releases still work. OBS selects plugin resources from its UI language. The installer has its own language selector.

| README | OBS locale | Installer switch |
| --- | --- | --- |
| [English](../README.md) | en-US | /LANG=en |
| [简体中文](README.zh-CN.md) | zh-CN | /LANG=zh |
| [繁體中文](README.zh-TW.md) | zh-TW | /LANG=tw |
| [日本語](README.ja-JP.md) | ja-JP | /LANG=ja |
| [한국어](README.ko-KR.md) | ko-KR | /LANG=ko |

## Traditional Chinese README and UI labels

Write the single Traditional Chinese README in natural conversational Cantonese. Describe what the reader wants to do and use the exact control names from the screenshots for each step. For example, “揀好內顯，再撳 **儲存**。” Use **繁體中文** as the link text everywhere in the README navigation.

The existing zh-TW resources supply the interface shown in the screenshots. Keep their terminology when quoting controls. In prose, introduce a familiar term alongside the label when needed, as in “碼率（介面寫「位元率」）”.

| Meaning | Existing zh-TW terminology |
| --- | --- |
| Integrated / discrete GPU | 內顯／獨顯 |
| Plugin | 外掛 |
| Bitrate | 位元率 |
| Keyframe | 關鍵影格 |
| Profile | 設定檔 |
| Preset | 預設組態 |
| File / folder | 檔案／資料夾 |
| Software / driver | 軟體／驅動程式 |
| System memory | 系統記憶體 |
| Save / uninstall | 儲存／解除安裝 |
| Log file | 記錄檔 |
| Start Streaming (OBS control) | 開始串流 |

Use **直播** for the creator's activity and **串流** for OBS controls and the transport operation when that reads naturally. Keep the original screenshots, GPU model names, codec identifiers, AMF Bridge, persisted IDs, commands and filenames.

The plugin and installer continue to use their existing translations. Preserve the author notices and the original record of the Inno Setup language selector adjustment in [THIRD-PARTY.md](../THIRD-PARTY.md).

## Review and validation

1. Read each instruction aloud and check it against the English guide and the actual controls. Verify error conditions, numbers, units, links, commands and the limits of the reported tests.
2. Keep plugin keys and installer messages synchronized. Preserve every installer placeholder such as %1 and %2.
3. Run **node scripts/check-locales.mjs**. Build output and installer tests must include zh-TW.
4. Inspect the actual OBS property labels, Tools dialog, installer selector and discovery page for clipping or incorrect glyphs. Capture genuine UI in the matching language.
5. Keep historical test records tied to their original versions. A new locale does not broaden GPU, codec or streaming-platform validation.

## 繁體中文

繁體中文入門指南得一份，頁頂嘅連結就寫「繁體中文」。寫正文嗰陣，諗吓平時會點用粵語教人揀卡同開台，讀出嚟順口先算。淨係將簡體字轉做繁體字，好多時連句子都唔順。

講操作就跟返畫面上嘅選單同掣名。譬如寫「揀好內顯，再撳 **儲存**」，讀者就知要撳邊個掣。顯示卡型號、編碼格式、指令同檔名都要跟足原文。記得對清楚出錯條件、數字、單位同測試範圍。

如果改動介面翻譯，要保留 %1、%2 等佔位符，亦要喺 OBS 同安裝程式度睇吓啲字有冇顯示唔晒。五語檢查會核對鍵名同佔位符，意思啱唔啱、講法順唔順就要靠人睇。
