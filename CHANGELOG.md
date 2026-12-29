# Changelog

## 06 R4 · 2026-12-29

### 保留與清理載具

- **同款車可以重複生成。** 在「生成器」調整「保留多台載具」和「載具保留上限」。每次啟動時預設開啟，上限 20 台，可調整為 1～20 台。關閉後從下次叫車起只保留最新一台，受保護的車輛除外。這項功能只記錄本次遊玩中確認生成的載具。
- **先確認新車，再換掉空車。** 到達上限時優先替換最早生成的可清除空車。若沒有空車可換，會暫停叫車並提示原因。等待期間若有人上車或掛接拖車，受保護的車會留下，數量可能暫時超過設定上限。
- **新增「清除生成的空車」。** 略過有人乘坐、已掛接和狀態不明的載具。清除後會顯示處理結果。路上的一般車輛不列入清單。

### 武器分類與選單操作

- **武器改為分層瀏覽。** 在「本機 → 武器」查看手槍、左輪手槍、衝鋒槍、步槍等分類和各類數量。額外項目依遊戲回傳結果顯示。
- **搜尋範圍隨頁面切換。** 在武器首頁按 `/` 搜尋全部。在分類內按 `/` 只搜尋該類。按 `Esc` 清除搜尋，再按一次返回原分類位置。物品欄已滿時，原有裝備仍可能掉到地面。
- **保留舊版排序。** 從 R3 升級時，武器會沿用原本在各類中的順序。使用 `Home` 重新排列分類後，重開遊戲仍會保留各類內的排序。
- **更新返回提示與按鍵交接。** 直式與雙欄選單均提示 `Esc` 返回。支援選單狀態查詢的載入器可在選單淡出和按鍵放開前繼續攔住輸入。若載入器標示設定視窗正在接收輸入，修改器會暫停選單操作，降低 F4、F5 或手把誤觸的機會。

### 自動維修、車流與行人

- 自動維修會參考車身、引擎及油箱狀態。可讀數值都正常時略過修復。讀不到狀態時仍可修車，每秒最多一次。
- 將車流或行人密度設為零時，也會在支援的環境下抑制新車輛或行人出現。「清除行人和車流」優先於密度預設和滑桿。

### 升級與已知狀況

- 沿用 06 鍵位與設定格式。從 R1～R3 升級時先關閉遊戲，將舊 DLL 和設定檔備份到模組目錄外，再替換 `ghst-trainer.dll`。保留原有設定、快捷鍵、配置和排序。若整合包會驗證檔案，請依整合包的方式更新。
- 若自訂叫車快捷鍵或叫車逾時後持續顯示「另有未確認的叫車」，選單會暫停叫車以保護原車。清除空車不會重設這個狀態。請先儲存進度，再重新啟動遊戲。
- 適用於 Windows x64、Xbox 1.0.2.1 與相容單機載入器。壓縮包只提供修改器、設定範例及文件。選單預覽及離線測試已完成，發行包尚未進入遊戲實測。R3 記錄的暫停選單閃退原因仍未確定。

### 相對 R3 的原始碼變更

06 貢獻者於 2026-12-29 整合以下變更。部分內部名稱保留開發版編號，以維持介面和設定相容性。

- `crates/ghst-trainer/src/` 修改 `lib.rs`、`game_actions.rs`。在 `game_actions/` 新增 `garage08.rs`，修改 `ground.rs`、`more.rs`、`nat.rs`。
- `crates/leonida-menu/src/` 修改 `app.rs`、`desk.rs`、`fleet.rs`、`input.rs`、`lib.rs`、`live.rs`、`model.rs`、`ordering.rs`、`panel.rs`、`poll.rs`、`spawn_zh.rs`、`weapons07.rs`。

## 06 R3 · 2026-12-15

### 載具與工程機具

- **新增「生成器 → 功能車」。** 依用途分成工程機具、拖吊與搬運、救援與計程車、警用車船與直升機、絞盤、拖車接頭、拖鉤、照明燈條。涵蓋 135 款車，共 232 個選項。這個數字包含同車不同配件與 21 個原車捷徑。原有 325 款車的入口和搜尋方式保留。
- **B3000 可以分別選夾爪或鏟斗。** 「工程機具」也收錄 CR5013 吊車拖鉤、Packer 推鏟等選項。原本「汽車 → 卡車及工業車」裡仍能找到一般 B3000 和夾爪版。搜尋 `claw` 可直接找到夾爪版。
- **換裝時會核對新車。** 只處理這次生成的車，同時找到多台符合條件的新車就取消換裝。選好配件後先等選單下方的結果，再上車。讀到配件代表已裝上，能否操作還要在遊戲中確認。部分勤務版本只會顯示已送出要求。

### 選單、搜尋與文字

- **擴充武器選單。** 保留原有 57 筆，啟動後由遊戲篩選額外項目。開發版在 1.0.2.1 的一次實測共列出 114 筆，實際筆數會隨環境而異。
- **改善搜尋結果的選取。** 這一頁輸入搜尋文字後會選中第一筆結果，固定開關暫時隱藏，畫面仍顯示目前的放置方式。方向鍵可切換結果與放置方式，Enter 確認，Esc 清除。沒有結果時會提示修改搜尋。直式和雙欄版面都已更新。
- **修正部分繁體中文字顯示為問號。** 建置時自動從選單和修改器原始碼收集字形，涵蓋新增的名稱和狀態提示。原始碼包已納入 `crates/leonida-menu/build.rs`。

### 動作結果與相容性

- **改善裝備清單的結果提示。** 新版會檢查遊戲回傳的狀態，失敗時在選單底部說明原因。四組預設改為逐項處理。**物品欄已滿時，原有裝備可能掉到地面。**
- 從 R1 或 R2 升級時，請保留個人設定、快捷鍵與選單排序。若使用會核對模組檔案的整合包，請依該整合包的更新方式安裝。
- 同期的 Caps Lock 畫面提示修正在載入器端。R3 只發行單機修改器，這份 DLL 不會改動載入器的提示或鍵位。

### 已知狀況

測試期間曾有一次在暫停選單中閃退的回報。目前無法確定原因，R3 未包含針對這次閃退的修正。

### 相對 R2 的原始碼變更

2026-12-15 更新下列檔案。部分內部模組名稱沿用開發時的 07 識別碼，公開發行名稱仍為 GHST Trainer 06。

- `crates/ghst-trainer/src/` 修改 `game_actions.rs`。在 `game_actions/` 新增 `b3000.rs`、`jobs.rs`、`weapons07.rs`，修改 `ground.rs`、`more.rs`、`viper.rs`。
- `crates/leonida-menu/` 新增 `build.rs`。在 `src/` 新增 `fleet.rs`、`weapons07.rs`，修改 `app.rs`、`desk.rs`、`gdi.rs`、`lib.rs`、`live.rs`、`model.rs`、`panel.rs`、`spawn_zh.rs`、`tree.rs`。
- `crates/leonida-sites/src/` 更新 `natives.rs` 的離線相容性測試。

## 06 R2 · 2026-12-13

### 新增

- **載具生成器可按車種瀏覽。** 汽車與摩托車的分類現在可以點進去。先選「超級跑車」等車種，再選車款才會生成；按 `/` 可搜尋車種或車名。原有 325 筆載具都保留在清單中。
- **選單項目可以自己排序。** 按 `Home` 進入排序模式，用小鍵盤 `−` 上移、`+` 下移，再按 `Home` 完成。每次移動都會自動儲存，重開後仍會保留，直式和雙欄選單都支援。
- **底部新增排序提示。** 「本機」和「生成器」的操作列會顯示 `Home 排序`，進入排序模式後改為 `Home 完成`。空間不足時會縮短提示，保留 Home 鍵的用途。

### 修正

- **小鍵盤導覽。** 修正 Num Lock 狀態影響選單操作的問題。兩種版面都能用實體小鍵盤 `5` 或 `6` 進入、`4` 返回；從車款清單返回時，游標會停在剛才選的車種。
- **穿牆移動方向。** 修正鏡頭轉向後，按 `W` 仍沿舊方向移動的問題。現在前進方向會跟隨鏡頭的水平朝向，空白鍵上升、Ctrl 下降。

### 相對 R1 的原始碼變更

- 2026-12-12 修改 `crates/ghst-trainer/src/game_actions/` 下的 `more.rs`、`travel.rs`。
- 2026-12-13 在 `crates/leonida-menu/src/` 新增 `ordering.rs`，修改 `app.rs`、`desk.rs`、`input.rs`、`lib.rs`、`live.rs`、`model.rs`、`paint.rs`、`panel.rs`、`poll.rs`、`spawn_zh.rs`、`tree.rs`。

## 06 單機衍生版 · 2026-12-12

上游基準為 GHST Trainer `v0.5.2`（`ce82c570c271ebfc2f510076862f09209f145394`）。06 貢獻者在 2026-12-11 至 2026-12-12 修改了下列部分。

- 選單與繁中顯示。加入直式與雙欄滑鼠介面、繁中分類、武器與載具中英對照、長名稱捲動，以及搜尋時的鍵盤處理。
- 快捷鍵與設定。可選 F4 或 F5 開關選單，儲存自訂鍵位，並在一般瀏覽與文字輸入間切換。06 的設定範例附上無限彈藥、無敵及通緝切換鍵。
- 移動與載具。地圖標記傳送會帶上當前乘坐的載具，自由移動可水平前進及獨立升降，下車或結束時還原碰撞狀態。
- 故事模式同伴。加入隊員生成、選取、跟隨、指揮及解散，調整「同伴管理」與「無限彈藥」的選單位置和提示。
- 原始碼整理。提供經核對的工具鏈版本、相依版本鎖定檔、06 設定範例及資料署名。Rust 檔案保留這次 06 開發快照的內容。

### Rust 原始碼相對上游的差異

- 新增 `ghst-trainer` (2) — `game_actions/squad.rs`、`game_actions/travel.rs`。
- 新增 `leonida-menu` (4) — `desk.rs`、`live.rs`、`panel.rs`、`spawn_zh.rs`。
- 修改 `ghst-trainer` (10) — `game_actions.rs`、`game_actions/character_swap.rs`、`game_actions/ground.rs`、`game_actions/more.rs`、`game_actions/nat.rs`、`game_actions/tpveh.rs`、`game_actions/viper.rs`、`game_actions/viper_port.rs`、`overlay.rs`、`place.rs`。
- 修改 `leonida-menu` (11) — `app.rs`、`config.rs`、`font.rs`、`gdi.rs`、`hotkeys.rs`、`input.rs`、`lib.rs`、`model.rs`、`paint.rs`、`poll.rs`、`tree.rs`。

## Upstream GHST Trainer history

## v0.5.2

- **13 vehicle names corrected** (changed; green and orange). ScriptHook VI's name table gives some models another
  vehicle's standout name, a standout's description or the wrong maker. Each is now the name in gta6master's
  `data/vehicles.tsv` (joined by model key), which agrees with the GTA Wiki's "Vehicles in GTA VI" list:
  phantom3 "Burnished Alvino" → "'81 JoBuilt Phantom Custom", slamvan "Glitterbomb APOC" → "'56 Vapid Slamvan",
  cypher "Cypher (custom Pegassi Vitello)" → "Übermacht Cypher", shuttle "Shuttle (custom Progen Emerus)" → "Vapid
  Shuttle", nepa "Nepa (custom '85 Dinka Blista)" → "Dingus Nepa", dubsta "Ambergris Torlan" → "Benefactor Dubsta",
  guardiantx2 "Ambrosia" → "Vapid Guardian TX2", yosemite1500 "Interstate Ambulance" → "Declasse Yosemite 1500",
  alvinov1 "Security (alvinov1)" → "Principe Alvino V1", ambulance2 "Ambulance 2" → "Interstate Ambulance",
  dorado "HVY Dorado" → "Bravado Dorado", intruder "BF Intruder" → "Karin Intruder", willard "Willard" → "Willard
  Transient". The list is still sorted by name, each model is listed once, and each stays under its game-class header
  (phantom3 Trucks & industrial, slamvan Muscle).
- **Picture pack as a separate release download.** The picture pack (`ghst-previews.zip`: 312 of 325 vehicles and 53
  of 57 weapons, all JPG) is attached to the release as its own download, not in the trainer zip and not in git.
  Settings > Previews and the README say to extract it into the mods folder, beside `ghst-trainer.dll`, so you get
  `mods\ghst-previews\vehicles\...` and `mods\ghst-previews\weapons\...`.

## v0.5.1

- **The in-world preview is gone.** v0.5.0's floating, spinning copy of the highlighted vehicle (spawned a few
  metres ahead) is removed with all its code (`game_actions/preview.rs`, the per-update hook, the menu's selection
  channel): nothing is spawned, frozen or left behind for a preview any more.
- **Preview box under the menu** (Settings > Previews, on by default; green and orange). While a vehicle or weapon
  row is highlighted, a box 12 px under the menu shows the picture and the row's name, laid out as
  `mockups/preview-vehicle.png` (480 x 320: PREVIEW header with the stars and Vehicle / Weapon, the picture fitted
  in a 464 x 216 well with rounded corners, the caption strip). It is painted on the CPU into the menu's own window;
  pictures are decoded by GDI+ (PNG, JPG, BMP; `gdiplus.dll` loaded on first use). **No pictures ship**, in git or
  in the release: put your own in `ghst-previews\vehicles\<model>.png` and `ghst-previews\weapons\<name>.png`
  beside the DLL (weapon names in lower case, `-` for spaces and signs: `duke-1922.png`). A row without a file shows
  "No picture" and the file it looked for. `ghst-previews/` is in `.gitignore`.
- **Motorbikes tab** (new, between Vehicles and Boats): Motorcycles (19) and Bicycles (8), green and orange. The tab
  bar narrows its pitch to fit ten tabs; the tab has its own icon.
- **Vehicles tab split by the game's own class** (gta6master's PS5 catalog, `category_en`, all 325 models matched):
  Regular (compacts, sedans, coupes) 52, SUVs & pickups 43, Muscle 15, Sports 13, Exotic (super) 7, Classics 9,
  Off-road 6, Vans, buses & utility 33, Trucks & industrial 21, Emergency 4, Military 3, Trailers 28, Trains 9. The
  game has no luxury class, so there is no Luxury group. Headers hide while you type, so search lists every model.
  Models of `ghst-trainer-vehicles.txt` the catalog lacks come first under Your list. Every model is on exactly one
  tab, once (tested). `classes::TRAINS` gains airmule, metromule and tankercar (Teleport vehicle leaves them alone).
- **Register vehicle fixed** (green and orange). Cause: it only cleared the stolen flag, set the owned-by-player
  flag, unlocked and removed the tracker, then told you to drive into a Paint & Spray; nothing the game keeps as
  ownership was changed, and its one log line said `spawnclean: register:`. Now it also does what worldsmith by
  worldsmithh's `garage::legitimize` does on a car (re-implemented, credited in NOTICE.md): the owned decorator
  `0x05C88851` and `0x2819DF1C` on, `0xEFBEAB71` off (`DECOR_SET_BOOL`), `_0x61DEA2C9752A9062 (vehicle, false)` and
  `SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER`, reads the decorators and the stolen flag back, and says "Registered" only
  if the car reads not stolen with the owned decorator on. Each step is a `register:` log line. Not done: adding the
  car to your garage list (worldsmith's inventory record needs functions at fixed offsets not verified for 1.0.2.1).

## v0.5.0

Trainer VI features GHST was missing, worldsmith by worldsmithh's methods re-implemented in GHST's own code (no
worldsmith code copied; credited in NOTICE.md). All new or changed rows are green and orange: test them in game.

- **God mode: damage-multiplier fallback.** God mode now also sets the player's 19 damage multipliers to 0 (back
  to 1 when off) with the title's `Ped_SetDamageMultiplier` (VIper's `PED_SET_DAMAGE_MULTIPLIER`, +0x04BE3640,
  found by VIper's bytes), as worldsmith's `set_god` does when `SET_ENTITY_INVINCIBLE` is not enough. Both paths are
  logged; God mode only fails if both fail.
- **Police: one new row**, **Clear wanted level and heat** (worldsmith's `clear_all`: the police incident, the
  law's records on you and your vehicle, police reports). **Duplicate sweep:** the old **Clear wanted level** row
  is removed and its hotkey Shift+F5 (ini `clear_wanted`, unchanged) now runs Clear wanted level and heat. The
  **Wanted level** number (0-6) stays; the separate **+1 star** and **Max wanted** rows were dropped because the
  number already reaches 0-6.
- **Duplicate native constants:** `SET_ENTITY_HEADING` is now defined once (in `viper.rs`), and
  `IS_SCREEN_FADED_OUT` and `IS_CUTSCENE_PLAYING` once (in `character_swap.rs`); preview and teleport vehicle use
  those. Earlier, 7 other repeats were merged.
- **Money: preset buttons.** Player > Money is now eight buttons, **+$10,000, +$20,000, +$30,000, +$40,000,
  +$100,000, +$200,000, +$500,000, +$1,000,000**, each added at once through the game's inventory reward, and
  **Wallet & bank status**. If the new total would pass the $20,000 wallet limit, the limit is lifted first with
  the same safe write as v0.4.9's No wallet limit (only from $20,000 or the raised value). Removed from the page:
  the Amount picker, Add money, Set cash past $20,000 (dropped as redundant: the presets now go past $20,000 by
  themselves) and the No wallet limit toggle (its logic is internal now). `money:` log lines give the before
  balance and each step.
- **Money is on by default.** A missing `ghst-trainer.ini`, or an ini without the key, leaves Money on; only
  `money = no` under `[risky]` shows the gate message. The repo ships `ghst-trainer.ini` with `money = yes`, but
  the release zip is built by the workflow, which this token cannot change, so the zip still has only the example
  ini (also set to `money = yes`).
- **Teleport > Teleport vehicle to waypoint.** While you drive a land vehicle (not a boat, aircraft or train),
  moves the vehicle with you inside to the nearest road node to the map waypoint
  (`GET_CLOSEST_VEHICLE_NODE_WITH_HEADING`, corroborated, 7 slots), facing the road, on the ground, speed 0. Uses
  the same waypoint read as Teleport to waypoint. If no road node is found it refuses (safer than dropping the car
  on unknown ground). `tpveh:` log lines.
- **Settings > Previews** (on by default). While a vehicle list row is highlighted, a frozen, non-collidable,
  invincible copy of that vehicle floats 6 m in front of you and spins slowly (30 degrees a second). It waits
  350 ms for the selection to settle, asks for the model first, and is removed when the selection changes, you
  leave the list, close the menu, move more than 3 m, get in a vehicle, or a cutscene or fade starts. At most one
  preview. Weapon rows get no preview (no weapon-object creator in the NativeDB, no object delete in GHST). The
  5 probes of tasks/todo.md are logged as `preview: probe 1..5`. The Afterimage look is unchanged.

## v0.4.9

From acedeeno: on the LARP (CNF) build through Americas Launcher, the mod menu did not show up.

- **LARP (CNF) support.** LARP maps its copy of the game as `larp-image-<16 hex>.dll`
  (`crates/larp-loader/src/prepare.rs`, `PreparedImage::file_name`). GHST only knew `darner-image-*` and
  `victory-image-*`, so under LARP it never found the game and every game row stayed at
  `Not yet (step 1 of 4, the game's image)`. `larp-image-*` is now recognised too, and the log's first line names
  LARP when the host program is `larp.exe`. Darner and VIctory are unchanged.
- **New row: Player > Money > No wallet limit (RISKY)** (green and orange). The way worldsmith by worldsmithh lifts
  the cash limit (`core/src/wallet.rs`): the cash item's definition has a table of 16-byte limit entries, and the
  wallet slot `0xF8248DC6` holds $20,000. GHST finds that entry through the cash item it already locates for Set
  cash (no new fixed addresses), checks it holds $20,000, and writes `0x7FFFFFFF`; off puts $20,000 back. Any other
  value is left alone. Add money uses the raised limit while the row is on, so it no longer stops at $20,000 on
  GHST's side. Whether the game's own reward then goes past $20,000 is not known yet. Same `money = yes` switch;
  `no wallet limit` lines in the log.
- **Injector for the Original CNF** (`tools/ghst-inject.cmd` + `tools/ghst-inject.ps1`, in the zip). acedeeno is on
  the Original CNF (`%LOCALAPPDATA%\CNF-Larp`), which has no mods loader. The injector waits for `larp.exe`
  (another name with `ghst-inject.cmd <exe>`; by default it also takes `victory.exe` or `darner.exe`) and loads
  `ghst-trainer.dll` from its own folder into it with a remote thread calling `LoadLibraryW`. It says plainly when
  the DLL is missing, already loaded, not 64-bit, or when Windows refuses access (game running as administrator).
  `-Timeout <s>` stops waiting. worldsmith by worldsmithh's method (`tools/cnf-larp-inject.*` in Trainer VI),
  re-implemented; credited in the script headers and NOTICE.md. Windows' own functions only; no downloads.
- **One copy per game.** If GHST is loaded twice into the same process (a mods folder and the injector), the second
  copy logs `another copy of ghst-trainer is already loaded in this process ...` and does nothing: no second hook,
  keys or menu (`crates/ghst-trainer/src/single.rs`, a named mutex `Local\ghst-trainer-<pid>`).
- **Character: take over another ped, worldsmith by worldsmithh's way** (`core/src/swap.rs`). acedeeno confirmed the
  old Character swap (`SET_PLAYER_MODEL`) is broken. The Character tab now has, first:
  - **Switch Jason / Lucia**: takes over the partner the game keeps (`CHANGE_PLAYER_TO_PED` on the partner ped found
    through `GET_PARTNER_CHARACTER_HASH` -> `VI_GET_PERSISTENT_CHARACTER` -> `_GET_PERSCHAR_PED_INDEX`). Press again
    to go back.
  - **Play as nearest person**: the closest living person within 10 m who is not a story character.
  - **Yourself**: back into the ped you were before the first swap; a ped GHST made for you to play as is removed.
  - **Jason, Lucia, Mandy, Vicki** (Vicki is pinned now) and the rest of GHST's ped list, kept: a ped of that model is
    put beside you (GHST's companion spawn) and you take it over.
  A ped that GHST only has as an engine object is turned into the script reference natives take by the title's own
  function (modpapi/scripthook-vi `vi_ecs.h:14`, 0x1402A6520, found by its pattern; `EntityMakeRef`). Set cash's
  story-mode check still reads your model. Re-implemented; no worldsmith code is copied. Tests: the record of your
  own ped and of made peds across swaps. Stars: Switch Jason / Lucia, Play as nearest person, Yourself and the ped
  rows, green and orange.

## v0.4.8

Includes everything from v0.4.7, which was never released (the tag v0.4.7 stays as it is).

From acedeeno: spawned cars show a tracker icon and Paint & Spray will not register them.

- **New row: Vehicles > More vehicle options > Clean spawned cars** (green and orange; **on by default**). When a car the
  trainer spawned shows up, GHST marks it not stolen (`SET_VEHICLE_IS_STOLEN`, corroborated) and owned by you
  (`SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER`, corroborated; fro-trainer's "Mark as owned, not stolen",
  `trainer.hpp:1924-1929`, MIT). It also unlocks it (`SET_VEHICLE_DOORS_LOCKED` 1, corroborated) and removes its
  tracker part. The log has a `spawnclean:` line with what it read before and after (stolen, sprayable, lock,
  tracker part).
  - The tracker as a part: the game scripts use the literal "tracker" (`0x8C570222`) next to the vehicle part natives,
    and "integrated_tracker" (`0x3A402C7E`) next to the part remover and adder (modpapi `script_hashes.tsv:5066,
    2051`). gta6master uses the same remover for nitrous (`trainer_features.cpp:36`). Inferred, not yet seen in game.
- **New row: Remove tracker** (green and orange): the same clean on the car you're in.
- **New row: Register vehicle** (green and orange): the same clean, then drive into a Paint & Spray. The game has no
  registration native; the shop does the registering. This readies the car for it.
- **Preview box: not built.** A live 3D preview inside a box under the menu needs a render target, and the game's
  native table has none. A world-placed "window" preview is planned in `tasks/todo.md` with the probes it needs first.

- **Boats and helicopters left in the Vehicles tab** (acedeeno: "there's some boats and helicopters still in the car
  tab of vehicles"). The Boats and Aircraft lists in `classes.rs` were picked by hand and missed 14 models. They are
  now completed from the game's own vehicle categories (the 24 categories of the PS5 menu's vehicle table, as exported
  by gta6master, MIT, `analysis/ps5-vehicle-catalog.csv`; joined to our model names by model key):
  - Moved to **Boats** (10): blade500 (Blade 500), clarion (Clarion), cretacean (Rugger Cretacean), flatdeck
    (Flatdeck), fortune (Rugger Fortune), hemming (Rugger Hemming), nepa (Nepa), rhode (Rugger Rhode), tao (Nagasaki
    Tao), torlan (Torlan). Boats now has 32 models, the same number the category table has under Boats.
  - Moved to **Aircraft** (4): 216cstreamer (Streamer 216-C, Planes), crake (Decker Crake), dzy80 (DZY 80), dzy200 (DZY
    200) (Helicopters). Aircraft now has 23, the same as the table's Helicopters (12) plus Planes (11).
  - Trains (train, traincar2, freight, freightcar, freightgrain, metromule, metrotrain2, tankercar, airmule) have no
    tab and stay in Vehicles.
  - Test: `no_boat_helicopter_or_plane_is_left_in_the_vehicles_tab_and_each_is_in_its_own` walks all three tabs.
  - Stars: the 14 moved model rows (orange). The Boats and Aircraft tabs show orange from them.
- Stars: Clean spawned cars, Remove tracker and Register vehicle (green and orange); 14 moved model rows (orange).

## v0.4.6

- **New row: World > Traffic and people** (green and orange). One choice for traffic and pedestrians: Game's own, Off
  (cleared), Low (25%), Medium (50%), High (150%).
  - Every update it calls the game's per-frame density natives (`SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME`,
    `SET_RANDOM_VEHICLE_...` and `SET_PARKED_VEHICLE_...`, all corroborated; `SET_SCENARIO_PED_DENSITY_...`,
    corroborated; `SET_PED_DENSITY_...`, inferred-medium, the same native the existing Pedestrian density row already
    uses; all take one float, same as ViceMenu `menu.cpp:316-322`). On Game's own the two density sliders apply as
    before. No NPCs still forces both to 0, even if this row is Low, Medium or High.
  - Off (cleared) also calls `CLEAR_AREA` once (position, 50 m). ViceMenu's flag 0 (`menu.cpp:558`) was seen in game
    to change nothing (fro-trainer coverage.md:208, runs 33 and 52). The flag shipped scripts use most often,
    `0x0B5C0583`, removed the vehicles within the radius (fro-trainer run 54). Whether it also removes people is not
    confirmed. Cars and people further away go only as the game removes them. The help text says so.
- **JUGGERNAUT** (orange; acedeeno: "does not work at all"; v0.4.2 log: `Juggernaut on` at 1665.157 s, nothing after).
  - The throw never woke the cars it pushed. VIper's docs: a body at rest ignores pushes until woken
    (`Entity::activate_physics`, `query.rs:126-129`). Parked and idle cars, nearly all of them, did not move.
  - Each car is now woken with `ACTIVATE_PHYSICS` (NativeDB: corroborated, one entity; VIper's hash
    `0x0F1DF8CF8EFCEE52` in `viper-layout/src/game.rs:2152`) before the push.
  - Failures inside JUGGERNAUT were thrown away with no log line. The log now has `juggernaut:` lines for the first 8
    pushes (vehicle, distance, push) and the first 8 failures.
  - Not proven: the log shows no failure either way, so this is the strongest explanation, not a confirmed one.
- Stars: Traffic and people (green and orange); Traffic density (green and orange; help now says when it applies);
  Pedestrian density and No NPCs (orange; help updated); JUGGERNAUT and its strength (orange, changed).

## v0.4.5

From acedeeno's v0.4.2 log (neon crash) and requests:

- **Neon.** The v0.4.2 row "Neon" called `SUPPRESS_NEONS_ON_VEHICLE` (NativeDB: inferred-medium), which hides neons
  and cannot turn one on. The row "Light colour" next to it called `_SET_LIGHTS_COLOR_FOR_ENTITY` (NativeDB:
  "guide"), which sets the **headlight** colour. That is why changing the "neon colour" changed the headlights. The
  log has "Neon on" at 1679.7 s, five light colours (Black, Red, Orange, Yellow, Green) at 1681.7-1692.9 s, and then
  nothing: the game was gone after the last one. The cause of the crash itself is not proven (the native's argument
  types are only a guess).
  - New rows **Neon front, Neon sides, Neon rear** and **Neon colour**: dimmed. The game's native table has no native to
    turn a zone on or set a neon colour, and VIper, KillianG, gta6master and fro-trainer have none either.
  - The old Neon and Light colour rows are gone; the Light colour row is back as a dimmed row and calls nothing.
  - The vehicle Dirt row was checked: `SET_VEHICLE_DIRT_LEVEL` is corroborated (gta6master calls the same hash with a
    vehicle and a float), our call passes the same, and the log shows no use of it. No change.
- **God mode.** The Player row "Invincible" is now "God mode" (same behaviour). The ini key stays `invincible`, so
  existing ini files keep working; only its comment changed.
- **Stars.** The menu's star system now has four colours, which can combine: green = new and checked, orange = new or
  changed (test it in the game), red = broken, grey = pending. v0.4.5 stars what it touched and what is untested from
  v0.4.3 and v0.4.4: God mode (orange); Set cash (green and orange); Add money, Amount and Stars (orange); the four neon
  rows (green and grey); Light colour (red and grey). Settings > Stars shows the legend.

## v0.4.4

acedeeno asked for cash past the game's $20,000 limit ("make the limit 2m").

- **New row: Player > Money > Set cash past $20,000 (RISKY).** Back up your save first.
  - Writes the cash item's amount itself and adds the chosen Amount, up to $2,000,000. This is KillianG's way
    (gta6-mod-sdk `src/game/wallet.cpp` and `docs/build-6AF783D4.md`, MIT; credited in NOTICE.md).
  - Off unless `money = yes`. Dimmed unless the Money gate passes and all eleven functions it uses start with
    KillianG's 12-byte signatures for 1.0.2.1 (`set cash gate:` lines). Jason or Lucia only.
  - Writes nothing unless the item's amount, the game's balance (+0xb1ef00) and the game's cash (+0xb7c9e0)
    agree. Logs all three before, right after, and 5 s later, and says whether the game kept the amount.
  - Posts the HUD's "wallet updated" message as the game does; the HUD may redraw only on the next purchase.
  - Not tried in game: whether the game keeps, spends, saves or resets cash over $20,000.
- Add money (the game's reward) is unchanged: it still stops at $20,000.

## v0.4.3

From acedeeno's v0.4.2 log: the first money batch arrived, later ones never did, and the balance read stayed at
$20,000. The game caps carried cash at $20,000.

- **Money stops at the game's $20,000 cash limit.**
  - A request now adds only what fits under the limit: with $15,000 carried, $10M adds $5,000.
  - At the limit, it is refused at once with "the player already carries $X, the game's $20000 cash limit"
    instead of a batch that never arrives and 10 s of "Money is still being added".
  - It stops as soon as the balance reaches the limit, and waits 5 s (was 10 s) for a batch that does not show.
  - The limit is not raised. acedeeno asked for $2,000,000. No source GHST may use (gta6master, KillianG's SDK and
    menu, fro-trainer, VIper, Z-ROX, the native DB) says where 1.0.2.1 keeps or checks the limit, and GHST does
    not patch the game's memory on a guess.
- **Start-up log:** when the host is `victory.exe`, the first line no longer says VIctory: Darner can run under
  that name. The `init:` line that finds the image names the loader from the image's name (`darner-image-*` or
  `victory-image-*`).

## v0.4.2

Based on acedeeno's v0.4.1 log under Darner: the game was found and hooked and the rows were on, but money was
refused and the log stopped at 19.5 s.

- **Money gate.**
  - v0.4.1 required each of the three money addresses to start an entry of the executable's unwind table
    (`.pdata`), and refused the inventory getter at +0x2ede700.
  - Leaf functions (no stack, no saved registers) never have an unwind entry. This executable has them: KillianG's
    SDK lists +0x4380 (`ret`) and +0x8d04c0. So that check could refuse a correct address.
  - The .pdata section itself is fine: the same table placed 6,805 native handlers in that log.
  - An address now also passes as a leaf function's start: in code, inside no entry, 16-byte aligned, after padding,
    a `ret` or an entry's end, and not padding itself. An address inside a function is still refused.
  - Money is still off unless `money = yes`, and the build stamp must still be 1.0.2.1's.
  - The log now has a `money gate:` line for the .pdata table (size and entries) and for each address: section,
    entry, nearest entries below and above, the byte before it and the 16 bytes from it.
  - This is not a byte comparison: a wrong address can still crash the game.
- **Start-up log.**
  - A line the first time the game's update goes through the hook (seconds since GHST loaded).
  - A line once a player exists.
  - Every 30 s (10 times at most), the update count while there are no updates or no player yet.
  - The scan's "not found: the update step that reads the cheat buttons" now says it is expected: GHST's hook
    rewrote that call before the scan.
  - The keys lines say "the host program" instead of "victory.exe".

## v0.4.1

Runs under Darner (VIctory's renamed successor). Not tried in the game under Darner yet.

- **Fix: game rows stayed on "Not yet" under Darner.**
  - Cause: GHST only recognised VIctory's copy of the game, `victory-image-<hash>[-p<hash>].dll`. Darner names it
    `darner-image-<hash>.dll` or `darner-image-<hash>-p<hash>.dll` (`darner-loader/src/prepare.rs`,
    `PreparedImage::file_name`).
  - Fix: both names are now accepted, and the hash part must be hex. Unit tests cover both loaders, the `-p`
    variants, and names that must be refused (`.exe`, `darner.exe`, empty or non-hex hashes, other DLLs).
- **Clearer start-up log.**
  - The log's first line names the host program and the loader.
  - Each `init:` line about an image says which loader mapped it (Darner or VIctory).
  - A line says when the game first has no player, and when one turns up.
- **"Not yet" says which step is missing:**
  1. the game's image;
  2. the hook;
  3. the scan;
  4. the game's update through the hook;
  5. in the world (no player yet).

  Step 1 also says how many modules were loaded when GHST last looked.
- README: a "Using GHST with Darner" section, and where to switch money on (`money = yes` under `[risky]` in
  `ghst-trainer.ini`; the example ini ships in the zip).

No other feature, offset or the menu's look changed.

## v0.4.0

See the [upstream v0.4.0 release notes](https://github.com/ghstace/ghst-trainer/releases/tag/v0.4.0).
