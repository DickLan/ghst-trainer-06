# GHST Trainer 06 單機修改器

06 是以 GHST Trainer v0.5.2 為基礎的 GTA VI 故事模式修改版。這份 Rust 原始碼包含修改器 DLL、繁體中文選單、鍵盤與滑鼠介面，以及用於 Xbox 版 1.0.2.1 的遊戲介面定義。Cargo 套件沿用上游版號 0.5.2，「06」是此衍生版的名稱。[上游基準](https://github.com/ghstace/ghst-trainer/tree/ce82c570c271ebfc2f510076862f09209f145394)

## 下載與安裝

[下載 06 R3 Windows x64 免編譯版（ZIP）](https://github.com/DickLan/ghst-trainer-06/releases/download/trainer06-r3/ghst-trainer-06-r3-windows-x64.zip) · [版本說明與 SHA-256](https://github.com/DickLan/ghst-trainer-06/releases/tag/trainer06-r3)

解壓縮並正常結束遊戲後，把 `ghst-trainer.dll` 放到相容單機載入器的模組目錄。首次安裝可把 `ghst-trainer-06.example.ini` 複製到 DLL 旁，命名為 `ghst-trainer.ini`。若已有個人設定，請先備份再比對。進入故事模式後，按 **F4 或 F5** 開啟選單。

從 R1 或 R2 升級時，正常結束遊戲，先備份舊版 DLL，再替換 DLL。保留 `ghst-trainer.ini`、`ghst-hotkeys.ini`、`ghst-profile.ini` 和 `ghst-order.ini`。若整合包會驗證模組檔案，請使用整合包提供的更新方式。

## R3 新功能

[完整更新紀錄](CHANGELOG.md) · [上一版 R2](https://github.com/DickLan/ghst-trainer-06/releases/tag/trainer06-r2)

- **按用途找車。** 從「生成器 → 功能車」進入 8 個分類，涵蓋 135 款車、232 個選項。原有車款仍在原來的分類。
- **選擇工程配件。** 在「工程機具」選 B3000 夾爪版或鏟斗版，也能試試 CR5013 吊車拖鉤和 Packer 推鏟。等選單下方顯示換裝結果後再上車。部分配件可能只有外觀差異。
- **改善清單與搜尋。** 擴充武器選單，修正中文字顯示成問號和搜尋結果未選中的問題。清單會依遊戲環境調整。物品欄滿時，原有裝備可能掉到地面。

<img src="docs/utility-06.png" width="820" alt="R3 雙欄選單預覽，工程機具列出 B3000 夾爪和鏟斗、CR5013 吊車拖鉤及 Packer 推鏟">

上圖由 R3 的選單測試產生。各配件的操作效果仍需進入遊戲確認。

## 直式選單範例

<img src="docs/menu-06.png" width="440" alt="GHST 06 繁體中文直式選單，本機分頁列出自身、武器、載具、傳送、顯示、世界、其他和設定，右上角顯示 Home 排序">

這張截圖拍於底部提示更新前。從 R2 起，選單在「退格返回」右邊也會顯示 **Home 排序**。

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
