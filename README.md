# GHST Trainer 06 單機修改器

06 是以 GHST Trainer v0.5.2 為基礎的 GTA VI 故事模式修改版。這份 Rust 原始碼包含修改器 DLL、繁體中文選單、鍵盤與滑鼠介面，以及用於 Xbox 版 1.0.2.1 的遊戲介面定義。Cargo 套件沿用上游版號 0.5.2，「06」是此衍生版的名稱。[上游基準](https://github.com/ghstace/ghst-trainer/tree/ce82c570c271ebfc2f510076862f09209f145394)

## 下載與安裝

[下載 06 R4 Windows x64 免編譯版（ZIP）](https://github.com/DickLan/ghst-trainer-06/releases/download/trainer06-r4/ghst-trainer-06-r4-windows-x64.zip) · [版本說明與 SHA-256](https://github.com/DickLan/ghst-trainer-06/releases/tag/trainer06-r4)

解壓縮並正常結束遊戲後，把 `ghst-trainer.dll` 放到相容單機載入器的模組目錄。首次安裝可把 `ghst-trainer-06.example.ini` 複製到 DLL 旁，命名為 `ghst-trainer.ini`。若已有個人設定，請先備份再比對。進入故事模式後，按 **F4 或 F5** 開啟選單。

從 R1、R2 或 R3 升級時，請先關閉遊戲，把舊 DLL 和設定檔備份到模組目錄外，再替換 DLL。保留 `ghst-trainer.ini`、`ghst-hotkeys.ini`、`ghst-profile.ini` 和 `ghst-order.ini`。若整合包會驗證模組檔案，請使用整合包提供的更新方式。

## R4 新功能

[完整更新紀錄](CHANGELOG.md) · [上一版 R3](https://github.com/DickLan/ghst-trainer-06/releases/tag/trainer06-r3)

### 同款車也能保留多台

「生成器」裡的「保留多台載具」每次啟動時預設開啟，上限為 **20 台**，可用小鍵盤 `−` 和 `+` 調成 1～20 台。調整後從下次叫車開始生效。達到上限時，新車確認生成後才會嘗試替換最早的空車。

<img src="docs/fleet-06.png" width="820" alt="生成器右欄的保留多台載具、載具保留上限 20 台和清除生成的空車">

「清除生成的空車」只處理這次遊玩中由選單生成並確認的車。有人乘坐、已掛接或狀態不明的車會留下。如果已達上限又沒有空車可替換，先下車或解除掛接，再重新叫車。若反覆看到「另有未確認的叫車」，請先儲存進度並重新啟動遊戲。

### 依分類找武器

在「本機 → 武器」按 `/` 搜尋全部，或先按 `Enter` 進入手槍、步槍等分類，再按 `/` 搜尋該類。搜尋中按 `Esc` 清除，再按一次 `Esc` 就能回到原本選取的分類。R4 會分開儲存分類順序和各類內的項目順序，從 R3 升級時會沿用類別內的排序。

<img src="docs/weapons-06.png" width="820" alt="武器分類選單，選中手槍，右側數字顯示各類的項目數">

以上兩張圖由 R4 選單測試產生。額外分類和項目會依遊戲回傳的清單顯示。R4 也調整了自動維修、車流和行人密度控制。選單關閉時的按鍵保護需要載入器支援。

## R3 功能車

- **按用途找車。** 從「生成器 → 功能車」進入 8 個分類，涵蓋 135 款車、232 個選項。原有車款仍在原來的分類。
- **選擇工程配件。** 在「工程機具」選 B3000 夾爪版或鏟斗版，也能試試 CR5013 吊車拖鉤和 Packer 推鏟。等選單下方顯示換裝結果後再上車。部分配件可能只有外觀差異。
- **改善清單與搜尋。** 擴充武器選單，修正中文字顯示成問號和搜尋結果未選中的問題。清單會依遊戲環境調整。物品欄滿時，原有裝備可能掉到地面。

<img src="docs/utility-06.png" width="820" alt="R3 雙欄選單預覽，工程機具列出 B3000 夾爪和鏟斗、CR5013 吊車拖鉤及 Packer 推鏟">

上圖由 R3 的選單測試產生。各配件的操作效果仍需進入遊戲確認。

## 直式選單範例

<img src="docs/menu-06.png" width="440" alt="GHST 06 繁體中文直式選單，本機分頁列出自身、武器、載具、傳送、顯示、世界、其他和設定，右上角顯示 Home 排序">

這張舊版實機截圖示範直式版面。R4 的操作提示已更新為 **Esc 返回** 和 **Home 排序**。

## 06 的操作

F4 或 F5 開關選單，可在設定裡保留其中一個。直式清單與雙欄滑鼠介面共用項目和快捷鍵。在支援搜尋的清單中，按主鍵盤 `/` 輸入英文名稱。載具與武器清單可同時顯示繁中和原名。

- **調整順序**　按 `Home` 進入排序模式，用小鍵盤 `−` 上移、`+` 下移，再按 `Home` 完成。順序會自動儲存到 `ghst-order.ini`。
- **瀏覽載具**　在「生成器」選汽車或摩托車，先選車種，再選車款。按小鍵盤 `5` 或 `6` 進入，按 `4` 回到上一層。

採用下方的 06 設定範例時，可用 F11 切換永不通緝、F12 切換無敵、Insert 切換無限彈藥。小鍵盤 3 前往地圖標記，小鍵盤 7 切換自由移動。從「同伴管理」生成隊員後，預設可用小鍵盤 1 指定瞄準中的 NPC 為隊伍目標。已儲存的個人按鍵配置會影響實際鍵位。

## 從原始碼建置

在 64 位元 Windows 安裝 Rust 和 Visual Studio C++ Build Tools（MSVC x64 與 Windows SDK）。儲存庫的 `rust-toolchain.toml` 指定 Rust 1.98.1。在儲存庫根目錄執行以下命令。

```powershell
cargo test --locked --workspace
cargo build --locked --release --target x86_64-pc-windows-msvc -p ghst-trainer
```

建置輸出為 `target/x86_64-pc-windows-msvc/release/ghst_trainer.dll`。使用相容且支援此模組的單機載入器時，將 DLL 命名為 `ghst-trainer.dll`，依載入器的說明放入模組目錄。需要 06 鍵位時，把 `ghst-trainer-06.example.ini` 複製到 DLL 旁，命名為 `ghst-trainer.ini`。另一份 `ghst-trainer.example.ini` 是上游預設值，也是設定解析測試的輸入。上游預設將 F5 綁給生成載具，與 06 選單開關共用按鍵。06 範例已關閉該載具鍵位。從選單儲存按鍵或配置時，修改器會在設定檔旁寫入 `ghst-hotkeys.ini` 或 `ghst-profile.ini`。

這份倉庫的範圍是單機修改器。遊戲、載入器、其滑鼠與控制補丁，以及私人啟動配置須由使用者另備。遊戲內的滑鼠交接和角色操控也取決於載入器。工作區測試涵蓋選單、設定和動作邏輯，實際遊戲相容性須另外驗證。測試裡的預覽圖輸出預設略過，需要時可執行 `cargo test --locked -p leonida-menu writes_an_afterimage_preview -- --ignored`。

## 授權與來源

本衍生版依 GNU GPL 第 3 版或更新版本提供。06 的修改及日期記在變更紀錄，沿用的程式碼與資料保留各自的來源和授權。特別致謝 **worldsmith by worldsmithh** 對上游錢包與角色功能的貢獻。[變更紀錄](CHANGELOG.md) · [授權全文](LICENSE) · [署名與資料來源](NOTICE.md) · [第三方授權](THIRD_PARTY.md)
