//! Story mode. Identifier candidates from the offline name table and the 1.0.2.1
//! text index (https://kerosene.gg/research/database/weapons/). A text key is
//! never sufficient. Only the title-thread validation result goes into F4.
use crate::model::{Item, Kind};
use std::sync::OnceLock;
pub const SHOCKER: u32 = 0xf591e1d5;
pub const UNARMED: u32 = 0x5595784f;
pub(crate) const GROUPS: [(&str, &str); 6] = [
    ("hdr.weapon.special07", "特殊裝備"),
    ("hdr.weapon.ext07", "其他槍款"),
    ("hdr.weapon.blades07", "刀具"),
    ("hdr.weapon.tools07", "近戰與工具"),
    ("hdr.weapon.sports07", "運動與趣味"),
    ("hdr.weapon.extra07", "其他遊戲道具"),
];
pub struct Candidate {
    pub id: &'static str,
    pub hash: u32,
    pub en: &'static str,
    pub zh: &'static str,
    group: usize,
}
// The eight lowercase digits double as the existing weapon.<hex> action id.
#[rustfmt::skip]
pub static CANDIDATES:&[Candidate]=&[
Candidate{id:"weapon.f591e1d5",hash:0xf591e1d5,en:"Coil Shocker",zh:"電擊槍",group:0},
Candidate{id:"weapon.cecd88ab",hash:0xcecd88ab,en:"Arras Flasher",zh:"阿拉斯 信號槍",group:0},
Candidate{id:"weapon.9c7767fe",hash:0x9c7767fe,en:"Arras Bullhead",zh:"阿拉斯 魚槍",group:0},
Candidate{id:"weapon.a2fb1cae",hash:0xa2fb1cae,en:"Gas Can",zh:"汽油桶",group:0},
Candidate{id:"weapon.b6bbbe49",hash:0xb6bbbe49,en:"Proximity Mine",zh:"感應地雷",group:0},
Candidate{id:"weapon.58a6daa2",hash:0x58a6daa2,en:"Klose K17 MCD",zh:"克洛澤 K17 改裝版",group:1},
Candidate{id:"weapon.b46f4efe",hash:0xb46f4efe,en:"Girardi ES18",zh:"吉拉迪 ES18",group:1},
Candidate{id:"weapon.edda1bf8",hash:0xedda1bf8,en:"Vom Feuer VF5C",zh:"馮費爾 VF5C",group:1},
Candidate{id:"weapon.01b42dd9",hash:0x01b42dd9,en:"Kozlov Hind",zh:"科茲洛夫 雌鹿",group:1},
Candidate{id:"weapon.cf339c0d",hash:0xcf339c0d,en:"Hillinger M306 TMR",zh:"希林格 M306 TMR",group:1},
Candidate{id:"weapon.c4e9d4ed",hash:0xc4e9d4ed,en:"Shrewsbury SMS-01",zh:"什魯斯伯里 SMS-01",group:1},
Candidate{id:"weapon.73c0e6bd",hash:0x73c0e6bd,en:"Fortune & Son Gorse 425",zh:"福運父子 金雀花 425",group:1},
Candidate{id:"weapon.218cbd7d",hash:0x218cbd7d,en:"Girardi Verro",zh:"吉拉迪 維羅",group:1},
Candidate{id:"weapon.f6a49c8c",hash:0xf6a49c8c,en:"Shrewsbury Hobo",zh:"什魯斯伯里 流浪漢",group:1},
Candidate{id:"weapon.dd26fa33",hash:0xdd26fa33,en:"Mason & Keen Shortstraw",zh:"梅森與基恩 短籤",group:1},
Candidate{id:"weapon.7f0243fe",hash:0x7f0243fe,en:"Pistol",zh:"手槍",group:1},
Candidate{id:"weapon.a13bcf8e",hash:0xa13bcf8e,en:"Assault Rifle",zh:"突擊步槍",group:1},
Candidate{id:"weapon.e33bf980",hash:0xe33bf980,en:"Shotgun",zh:"霰彈槍",group:1},
Candidate{id:"weapon.1f1a340c",hash:0x1f1a340c,en:"Fillet Knife",zh:"魚片刀",group:2},
Candidate{id:"weapon.3def9f33",hash:0x3def9f33,en:"Switchblade",zh:"彈簧刀",group:2},
Candidate{id:"weapon.4969611c",hash:0x4969611c,en:"Combat Knife",zh:"戰鬥刀",group:2},
Candidate{id:"weapon.8a545ec9",hash:0x8a545ec9,en:"Vegetable Knife",zh:"蔬菜刀",group:2},
Candidate{id:"weapon.8d6185fc",hash:0x8d6185fc,en:"Bushcraft Knife",zh:"野外刀",group:2},
Candidate{id:"weapon.98e79c22",hash:0x98e79c22,en:"Chef's Knife",zh:"主廚刀",group:2},
Candidate{id:"weapon.a17b7528",hash:0xa17b7528,en:"Survival Knife",zh:"求生刀",group:2},
Candidate{id:"weapon.bb98e9a9",hash:0xbb98e9a9,en:"EDC Knife",zh:"隨身刀",group:2},
Candidate{id:"weapon.d5b28de0",hash:0xd5b28de0,en:"Cleaver",zh:"剁刀",group:2},
Candidate{id:"weapon.ec26da4a",hash:0xec26da4a,en:"Diving Knife",zh:"潛水刀",group:2},
Candidate{id:"weapon.f575ff13",hash:0xf575ff13,en:"Switchblade (Alt)",zh:"彈簧刀 變體",group:2},
Candidate{id:"weapon.027df103",hash:0x027df103,en:"Sledgehammer",zh:"大鐵槌",group:3},
Candidate{id:"weapon.2ada4ba0",hash:0x2ada4ba0,en:"Pipe Wrench",zh:"管鉗",group:3},
Candidate{id:"weapon.2edafb4b",hash:0x2edafb4b,en:"Pipe",zh:"鐵管",group:3},
Candidate{id:"weapon.304358ed",hash:0x304358ed,en:"Baton",zh:"警棍",group:3},
Candidate{id:"weapon.3bb4edf6",hash:0x3bb4edf6,en:"Claw Hammer",zh:"羊角槌",group:3},
Candidate{id:"weapon.44b3e022",hash:0x44b3e022,en:"Spade",zh:"尖鏟",group:3},
Candidate{id:"weapon.535741a4",hash:0x535741a4,en:"Wrench",zh:"扳手",group:3},
Candidate{id:"weapon.573fe73a",hash:0x573fe73a,en:"Claw Hammer #2",zh:"羊角槌 2",group:3},
Candidate{id:"weapon.6531e559",hash:0x6531e559,en:"Wrench #2",zh:"扳手 2",group:3},
Candidate{id:"weapon.72e7b75c",hash:0x72e7b75c,en:"Mallet",zh:"木槌",group:3},
Candidate{id:"weapon.92b24a47",hash:0x92b24a47,en:"Club Hammer",zh:"短柄大槌",group:3},
Candidate{id:"weapon.a856495a",hash:0xa856495a,en:"Aluminum Bat",zh:"鋁棒",group:3},
Candidate{id:"weapon.c64cc482",hash:0xc64cc482,en:"Torque Wrench",zh:"扭力扳手",group:3},
Candidate{id:"weapon.d39bacd9",hash:0xd39bacd9,en:"Crowbar",zh:"撬棍",group:3},
Candidate{id:"weapon.dc972f17",hash:0xdc972f17,en:"Pipe Wrench #2",zh:"管鉗 2",group:3},
Candidate{id:"weapon.dfd9e0ba",hash:0xdfd9e0ba,en:"Hammer",zh:"鐵槌",group:3},
Candidate{id:"weapon.e107d85a",hash:0xe107d85a,en:"Pipe Wrench #3",zh:"管鉗 3",group:3},
Candidate{id:"weapon.f59f9d17",hash:0xf59f9d17,en:"Claw Hammer #3",zh:"羊角槌 3",group:3},
Candidate{id:"weapon.fb1f3128",hash:0xfb1f3128,en:"Shovel",zh:"鏟子",group:3},
Candidate{id:"weapon.300aea9f",hash:0x300aea9f,en:"Football",zh:"美式足球",group:4},
Candidate{id:"weapon.48281305",hash:0x48281305,en:"Wheee Disc",zh:"飛盤",group:4},
Candidate{id:"weapon.665a20b5",hash:0x665a20b5,en:"Basketball",zh:"籃球",group:4},
Candidate{id:"weapon.673fe88a",hash:0x673fe88a,en:"Golf Club",zh:"高爾夫球桿",group:4},
Candidate{id:"weapon.74fbf8d2",hash:0x74fbf8d2,en:"Golf Club #2",zh:"高爾夫球桿 2",group:4},
Candidate{id:"weapon.7b806ace",hash:0x7b806ace,en:"Tennis Racket",zh:"網球拍",group:4},
Candidate{id:"weapon.9bfbea47",hash:0x9bfbea47,en:"Mini Football",zh:"迷你美式足球",group:4},
Candidate{id:"weapon.b77a8708",hash:0xb77a8708,en:"Easter Egg",zh:"彩蛋",group:4},
Candidate{id:"weapon.c35c9bf1",hash:0xc35c9bf1,en:"Volleyball",zh:"排球",group:4},
Candidate{id:"weapon.7d031916",hash:0x7d031916,en:".22 LR [1916]",zh:"其他道具",group:5},
Candidate{id:"weapon.d733b1a7",hash:0xd733b1a7,en:".338 Magnum [B1A7]",zh:"其他道具",group:5},
Candidate{id:"weapon.92f5e3a1",hash:0x92f5e3a1,en:".357 Magnum [E3A1]",zh:"其他道具",group:5},
Candidate{id:"weapon.3cce9a46",hash:0x3cce9a46,en:".38 Special [9A46]",zh:"其他道具",group:5},
Candidate{id:"weapon.ff62bc03",hash:0xff62bc03,en:".380 Cal [BC03]",zh:"其他道具",group:5},
Candidate{id:"weapon.88df12fd",hash:0x88df12fd,en:".44 Magnum [12FD]",zh:"其他道具",group:5},
Candidate{id:"weapon.48e84f9c",hash:0x48e84f9c,en:".45 Cal [4F9C]",zh:"其他道具",group:5},
Candidate{id:"weapon.ecd5bd09",hash:0xecd5bd09,en:".50 BFG [BD09]",zh:"其他道具",group:5},
Candidate{id:"weapon.3053ef4e",hash:0x3053ef4e,en:".50 Cal Pistol [EF4E]",zh:"手槍",group:5},
Candidate{id:"weapon.9cc2b16e",hash:0x9cc2b16e,en:".50 Magnum [B16E]",zh:"其他道具",group:5},
Candidate{id:"weapon.2107acb4",hash:0x2107acb4,en:"12-Gauge [ACB4]",zh:"其他道具",group:5},
Candidate{id:"weapon.01a40e9b",hash:0x01a40e9b,en:"3-Round Burst [0E9B]",zh:"其他道具",group:5},
Candidate{id:"weapon.6d5e5545",hash:0x6d5e5545,en:"40mm Grenade [5545]",zh:"其他道具",group:5},
Candidate{id:"weapon.2677c539",hash:0x2677c539,en:"5.56×45mm [C539]",zh:"其他道具",group:5},
Candidate{id:"weapon.3c4658e4",hash:0x3c4658e4,en:"5.7×28mm [58E4]",zh:"其他道具",group:5},
Candidate{id:"weapon.a92f0ef8",hash:0xa92f0ef8,en:"6.5mm [0EF8]",zh:"其他道具",group:5},
Candidate{id:"weapon.c9112b30",hash:0xc9112b30,en:"66mm Rocket [2B30]",zh:"其他道具",group:5},
Candidate{id:"weapon.592042f5",hash:0x592042f5,en:"7.62×39mm [42F5]",zh:"其他道具",group:5},
Candidate{id:"weapon.3e023216",hash:0x3e023216,en:"7.62×51mm [3216]",zh:"其他道具",group:5},
Candidate{id:"weapon.7b7a2465",hash:0x7b7a2465,en:"9mm [2465]",zh:"其他道具",group:5},
Candidate{id:"weapon.534c170a",hash:0x534c170a,en:"Advanced Sniper Rifle [170A]",zh:"狙擊步槍",group:5},
Candidate{id:"weapon.61c6ef2d",hash:0x61c6ef2d,en:"Armurerie de Belgique [EF2D]",zh:"其他道具",group:5},
Candidate{id:"weapon.2ac4081f",hash:0x2ac4081f,en:"Arras [081F]",zh:"其他道具",group:5},
Candidate{id:"weapon.a8e92e55",hash:0xa8e92e55,en:"Assault Machine Gun [2E55]",zh:"機槍",group:5},
Candidate{id:"weapon.b935906b",hash:0xb935906b,en:"Assault Rifle [906B]",zh:"步槍",group:5},
Candidate{id:"weapon.e9203a47",hash:0xe9203a47,en:"Assault Rifle [3A47]",zh:"步槍",group:5},
Candidate{id:"weapon.dbf16a2e",hash:0xdbf16a2e,en:"Assault SMG [6A2E]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.886950ec",hash:0x886950ec,en:"Auto Shotgun [50EC]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.b6617f6e",hash:0xb6617f6e,en:"Automatic Pistol [7F6E]",zh:"手槍",group:5},
Candidate{id:"weapon.185ae7b8",hash:0x185ae7b8,en:"Baseball Bat [E7B8]",zh:"棒球棍",group:5},
Candidate{id:"weapon.433e022d",hash:0x433e022d,en:"Battle Rifle [022D]",zh:"步槍",group:5},
Candidate{id:"weapon.9b1c613c",hash:0x9b1c613c,en:"Binoculars [613C]",zh:"望遠鏡",group:5},
Candidate{id:"weapon.848f20fb",hash:0x848f20fb,en:"Bohemia Zbraň Industries [20FB]",zh:"其他道具",group:5},
Candidate{id:"weapon.74c2bed3",hash:0x74c2bed3,en:"Bolt Action [BED3]",zh:"其他道具",group:5},
Candidate{id:"weapon.901e5fdc",hash:0x901e5fdc,en:"Boomer Launcher [5FDC]",zh:"發射器",group:5},
Candidate{id:"weapon.318e1251",hash:0x318e1251,en:"Break Action [1251]",zh:"其他道具",group:5},
Candidate{id:"weapon.a50e7da7",hash:0xa50e7da7,en:"Bullhead Speargun [7DA7]",zh:"魚槍",group:5},
Candidate{id:"weapon.cd64ed9f",hash:0xcd64ed9f,en:"Bullpup Rifle [ED9F]",zh:"步槍",group:5},
Candidate{id:"weapon.bb05e17e",hash:0xbb05e17e,en:"Burst Pistol [E17E]",zh:"手槍",group:5},
Candidate{id:"weapon.a6023444",hash:0xa6023444,en:"Camera [3444]",zh:"相機",group:5},
Candidate{id:"weapon.b4ceb6bd",hash:0xb4ceb6bd,en:"Carbine Rifle [B6BD]",zh:"步槍",group:5},
Candidate{id:"weapon.0ef7f5b4",hash:0x0ef7f5b4,en:"Coil [F5B4]",zh:"其他道具",group:5},
Candidate{id:"weapon.b2051b12",hash:0xb2051b12,en:"Combat Machine Gun [1B12]",zh:"機槍",group:5},
Candidate{id:"weapon.0a1a9ed3",hash:0x0a1a9ed3,en:"Combat Rifle [9ED3]",zh:"步槍",group:5},
Candidate{id:"weapon.5c8d3fbb",hash:0x5c8d3fbb,en:"Combat SMG [3FBB]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.f83634d3",hash:0xf83634d3,en:"Combat Shotgun [34D3]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.de4afad0",hash:0xde4afad0,en:"Combat Sniper Rifle [FAD0]",zh:"狙擊步槍",group:5},
Candidate{id:"weapon.88996b66",hash:0x88996b66,en:"Compact Assault Rifle [6B66]",zh:"步槍",group:5},
Candidate{id:"weapon.c92dc245",hash:0xc92dc245,en:"Compact Grenade Launcher [C245]",zh:"發射器",group:5},
Candidate{id:"weapon.23046c43",hash:0x23046c43,en:"Compact Military SMG [6C43]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.c911bfe8",hash:0xc911bfe8,en:"Compact Pistol [BFE8]",zh:"手槍",group:5},
Candidate{id:"weapon.7351511c",hash:0x7351511c,en:"Compact Revolver [511C]",zh:"左輪手槍",group:5},
Candidate{id:"weapon.820c695b",hash:0x820c695b,en:"Comshot 12 Shotgun [695B]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.cc393d09",hash:0xcc393d09,en:"Deever Tech [3D09]",zh:"其他道具",group:5},
Candidate{id:"weapon.f8633a63",hash:0xf8633a63,en:"Deever Tech DSG SMG [3A63]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.9badfc50",hash:0x9badfc50,en:"Double Action Revolver [FC50]",zh:"左輪手槍",group:5},
Candidate{id:"weapon.b4465a0d",hash:0xb4465a0d,en:"Double Barrel Sawed-Off [5A0D]",zh:"短管霰彈槍",group:5},
Candidate{id:"weapon.d5cbe3c6",hash:0xd5cbe3c6,en:"Double Barrel Shotgun [E3C6]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.6b44efe1",hash:0x6b44efe1,en:"Driver [EFE1]",zh:"開球木桿",group:5},
Candidate{id:"weapon.2f756162",hash:0x2f756162,en:"Duke [6162]",zh:"其他道具",group:5},
Candidate{id:"weapon.79ed8f18",hash:0x79ed8f18,en:"Duke 1922 Pistol [8F18]",zh:"手槍",group:5},
Candidate{id:"weapon.54be4720",hash:0x54be4720,en:"Duke 556 Assault Rifle [4720]",zh:"步槍",group:5},
Candidate{id:"weapon.98fd64c0",hash:0x98fd64c0,en:"Duke Mustang .357 Revolver [64C0]",zh:"左輪手槍",group:5},
Candidate{id:"weapon.9a4e3d8b",hash:0x9a4e3d8b,en:"FF-50 Sniper [3D8B]",zh:"狙擊步槍",group:5},
Candidate{id:"weapon.e41ed6a6",hash:0xe41ed6a6,en:"FF-SR Sniper [D6A6]",zh:"狙擊步槍",group:5},
Candidate{id:"weapon.f6850eb5",hash:0xf6850eb5,en:"FRA Assault Rifle [0EB5]",zh:"步槍",group:5},
Candidate{id:"weapon.06a216bd",hash:0x06a216bd,en:"Fairview Firearms [16BD]",zh:"其他道具",group:5},
Candidate{id:"weapon.ccca787d",hash:0xccca787d,en:"Fishing Rod [787D]",zh:"釣竿",group:5},
Candidate{id:"weapon.e2256499",hash:0xe2256499,en:"Flasher Flare Gun [6499]",zh:"信號槍",group:5},
Candidate{id:"weapon.eba4bbde",hash:0xeba4bbde,en:"Flashlight [BBDE]",zh:"手電筒",group:5},
Candidate{id:"weapon.322939ed",hash:0x322939ed,en:"Fortune & Son [39ED]",zh:"其他道具",group:5},
Candidate{id:"weapon.900714b7",hash:0x900714b7,en:"Full Auto [14B7]",zh:"其他道具",group:5},
Candidate{id:"weapon.bc1a27db",hash:0xbc1a27db,en:"GLR40 Launcher [27DB]",zh:"發射器",group:5},
Candidate{id:"weapon.3aa9ef96",hash:0x3aa9ef96,en:"Girardi [EF96]",zh:"其他道具",group:5},
Candidate{id:"weapon.da8c5bf2",hash:0xda8c5bf2,en:"Girardi AZ1200 Shotgun [5BF2]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.ba57f42a",hash:0xba57f42a,en:"Girardi ES18 Pistol [F42A]",zh:"手槍",group:5},
Candidate{id:"weapon.7a06f871",hash:0x7a06f871,en:"Girardi ES9 Pistol [F871]",zh:"手槍",group:5},
Candidate{id:"weapon.90617ee6",hash:0x90617ee6,en:"Girardi Super400 Shotgun [7EE6]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.1e83bcdb",hash:0x1e83bcdb,en:"Girardi Verro Shotgun [BCDB]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.7c9988a1",hash:0x7c9988a1,en:"Goodwin [88A1]",zh:"其他道具",group:5},
Candidate{id:"weapon.57b99612",hash:0x57b99612,en:"Gorse 425 Shotgun [9612]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.29a36c83",hash:0x29a36c83,en:"H&L .38 Revolver [6C83]",zh:"左輪手槍",group:5},
Candidate{id:"weapon.fa94b2a7",hash:0xfa94b2a7,en:"H&L Mediator Rifle [B2A7]",zh:"步槍",group:5},
Candidate{id:"weapon.57f8c9b6",hash:0x57f8c9b6,en:"H&L Morgan Revolver [C9B6]",zh:"左輪手槍",group:5},
Candidate{id:"weapon.86f4cc1d",hash:0x86f4cc1d,en:"H-AT Launcher [CC1D]",zh:"發射器",group:5},
Candidate{id:"weapon.c9b42369",hash:0xc9b42369,en:"Hammer [2369]",zh:"鐵槌",group:5},
Candidate{id:"weapon.e62be403",hash:0xe62be403,en:"Hauners Industries [E403]",zh:"其他道具",group:5},
Candidate{id:"weapon.c46868a4",hash:0xc46868a4,en:"Hawk & Little [68A4]",zh:"其他道具",group:5},
Candidate{id:"weapon.ef095c0c",hash:0xef095c0c,en:"Heathen Assault Rifle [5C0C]",zh:"步槍",group:5},
Candidate{id:"weapon.8fc7ef8a",hash:0x8fc7ef8a,en:"Heavy Pistol [EF8A]",zh:"手槍",group:5},
Candidate{id:"weapon.3058d715",hash:0x3058d715,en:"Heavy Revolver [D715]",zh:"左輪手槍",group:5},
Candidate{id:"weapon.4caa58ea",hash:0x4caa58ea,en:"Heavy SMG [58EA]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.3fe3e5e2",hash:0x3fe3e5e2,en:"Heavy Shotgun [E5E2]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.bd56db74",hash:0xbd56db74,en:"Heavy Sniper Rifle [DB74]",zh:"狙擊步槍",group:5},
Candidate{id:"weapon.9dcf0ea2",hash:0x9dcf0ea2,en:"Hillinger [0EA2]",zh:"其他道具",group:5},
Candidate{id:"weapon.d9b59571",hash:0xd9b59571,en:"Hunting Sniper Rifle [9571]",zh:"狙擊步槍",group:5},
Candidate{id:"weapon.c85c8ab8",hash:0xc85c8ab8,en:"Iron [8AB8]",zh:"鐵桿",group:5},
Candidate{id:"weapon.a4c79bde",hash:0xa4c79bde,en:"KVGA-12 Shotgun [9BDE]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.e1697765",hash:0xe1697765,en:"KZ-59 Assault Rifle [7765]",zh:"步槍",group:5},
Candidate{id:"weapon.83e01a9b",hash:0x83e01a9b,en:"Kalinga .50 Pistol [1A9B]",zh:"手槍",group:5},
Candidate{id:"weapon.247975d7",hash:0x247975d7,en:"Klose [75D7]",zh:"其他道具",group:5},
Candidate{id:"weapon.a3a53e1c",hash:0xa3a53e1c,en:"Klose K17 MCD Pistol [3E1C]",zh:"手槍",group:5},
Candidate{id:"weapon.857a5cd9",hash:0x857a5cd9,en:"Klose K17 Pistol [5CD9]",zh:"手槍",group:5},
Candidate{id:"weapon.6a3089e9",hash:0x6a3089e9,en:"Knife [89E9]",zh:"小刀",group:5},
Candidate{id:"weapon.c856abdf",hash:0xc856abdf,en:"Kozlov [ABDF]",zh:"其他道具",group:5},
Candidate{id:"weapon.fe23e55b",hash:0xfe23e55b,en:"Kozlov Hind Assault Rifle [E55B]",zh:"步槍",group:5},
Candidate{id:"weapon.331e81bd",hash:0x331e81bd,en:"LMG 6 Machine Gun [81BD]",zh:"機槍",group:5},
Candidate{id:"weapon.55230e04",hash:0x55230e04,en:"Laird 350 Sniper [0E04]",zh:"狙擊步槍",group:5},
Candidate{id:"weapon.9232efab",hash:0x9232efab,en:"Launcher [EFAB]",zh:"發射器",group:5},
Candidate{id:"weapon.fe4f1686",hash:0xfe4f1686,en:"M306 Rifle [1686]",zh:"步槍",group:5},
Candidate{id:"weapon.260e29a8",hash:0x260e29a8,en:"M306 TMR Rifle [29A8]",zh:"步槍",group:5},
Candidate{id:"weapon.a1a410af",hash:0xa1a410af,en:"M350 LMG [10AF]",zh:"輕機槍",group:5},
Candidate{id:"weapon.731a673b",hash:0x731a673b,en:"MK Longshot Shotgun [673B]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.afa633bb",hash:0xafa633bb,en:"MK Shortstraw Shotgun [33BB]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.aa6e1bab",hash:0xaa6e1bab,en:"Machine Gun [1BAB]",zh:"機槍",group:5},
Candidate{id:"weapon.91565d94",hash:0x91565d94,en:"Machine Pistol [5D94]",zh:"手槍",group:5},
Candidate{id:"weapon.eaf37d56",hash:0xeaf37d56,en:"Magnum Revolver [7D56]",zh:"左輪手槍",group:5},
Candidate{id:"weapon.49c9c264",hash:0x49c9c264,en:"Marksman Elite Rifle [C264]",zh:"步槍",group:5},
Candidate{id:"weapon.5cddcf5f",hash:0x5cddcf5f,en:"Marksman Rifle [CF5F]",zh:"步槍",group:5},
Candidate{id:"weapon.49b20f3c",hash:0x49b20f3c,en:"Mason & Keen [0F3C]",zh:"其他道具",group:5},
Candidate{id:"weapon.34af1db6",hash:0x34af1db6,en:"Micro SMG [1DB6]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.72d1da9d",hash:0x72d1da9d,en:"Military Pistol [DA9D]",zh:"手槍",group:5},
Candidate{id:"weapon.d993f28b",hash:0xd993f28b,en:"Military SMG [F28B]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.5b5c4885",hash:0x5b5c4885,en:"Mini Putter [4885]",zh:"迷你推桿",group:5},
Candidate{id:"weapon.0cfb4649",hash:0x0cfb4649,en:"Moreland 850 Shotgun [4649]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.bd7738e4",hash:0xbd7738e4,en:"Nipper .38 Pistol [38E4]",zh:"手槍",group:5},
Candidate{id:"weapon.e8200b5d",hash:0xe8200b5d,en:"PD-90 SMG [0B5D]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.ba5c92a6",hash:0xba5c92a6,en:"Pistol [92A6]",zh:"手槍",group:5},
Candidate{id:"weapon.015ed820",hash:0x015ed820,en:"Pump Action [D820]",zh:"其他道具",group:5},
Candidate{id:"weapon.f802b279",hash:0xf802b279,en:"Pump Action Shotgun [B279]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.2874e26d",hash:0x2874e26d,en:"Putter [E26D]",zh:"推桿",group:5},
Candidate{id:"weapon.0d8d730a",hash:0x0d8d730a,en:"Revolver [730A]",zh:"左輪手槍",group:5},
Candidate{id:"weapon.ffe8a461",hash:0xffe8a461,en:"Rocket Launcher [A461]",zh:"發射器",group:5},
Candidate{id:"weapon.bce93fe3",hash:0xbce93fe3,en:"Rotary Grenade Launcher [3FE3]",zh:"發射器",group:5},
Candidate{id:"weapon.062a5e7f",hash:0x062a5e7f,en:"SM-69 Sniper [5E7F]",zh:"狙擊步槍",group:5},
Candidate{id:"weapon.bcd8e602",hash:0xbcd8e602,en:"SMG [E602]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.7b06c824",hash:0x7b06c824,en:"SMS-01 Sniper [C824]",zh:"狙擊步槍",group:5},
Candidate{id:"weapon.f0322204",hash:0xf0322204,en:"Schlamm [2204]",zh:"其他道具",group:5},
Candidate{id:"weapon.61608186",hash:0x61608186,en:"Schlamm DRX Pistol [8186]",zh:"手槍",group:5},
Candidate{id:"weapon.457bfa09",hash:0x457bfa09,en:"Schlamm DW-9 SMG [FA09]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.e1fd32e0",hash:0xe1fd32e0,en:"Scorpio [32E0]",zh:"其他道具",group:5},
Candidate{id:"weapon.0905edb5",hash:0x0905edb5,en:"Scorpio Akulus Revolver [EDB5]",zh:"左輪手槍",group:5},
Candidate{id:"weapon.d8c4e146",hash:0xd8c4e146,en:"Semi-Auto [E146]",zh:"其他道具",group:5},
Candidate{id:"weapon.47da1db2",hash:0x47da1db2,en:"Semi-Auto Shotgun [1DB2]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.d75abf0b",hash:0xd75abf0b,en:"Semi-Auto Stubby Shotgun [BF0B]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.c79afbe5",hash:0xc79afbe5,en:"Service Pistol [FBE5]",zh:"手槍",group:5},
Candidate{id:"weapon.5bcc9b46",hash:0x5bcc9b46,en:"Shocker Stun Gun [9B46]",zh:"電擊槍",group:5},
Candidate{id:"weapon.4acfc529",hash:0x4acfc529,en:"Shotgun [C529]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.f8f8c23c",hash:0xf8f8c23c,en:"Shrewsbury [C23C]",zh:"其他道具",group:5},
Candidate{id:"weapon.cf54bb17",hash:0xcf54bb17,en:"Shrewsbury Drifter Shotgun [BB17]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.07cf1f5a",hash:0x07cf1f5a,en:"Shrewsbury Hobo Shotgun [1F5A]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.862cad44",hash:0x862cad44,en:"Single Shot [AD44]",zh:"其他道具",group:5},
Candidate{id:"weapon.369b15fb",hash:0x369b15fb,en:"Small Game Rifle [15FB]",zh:"步槍",group:5},
Candidate{id:"weapon.f31ca13a",hash:0xf31ca13a,en:"Small Game Rifle [A13A]",zh:"步槍",group:5},
Candidate{id:"weapon.c5377222",hash:0xc5377222,en:"Sniper Rifle [7222]",zh:"狙擊步槍",group:5},
Candidate{id:"weapon.d25ba34b",hash:0xd25ba34b,en:"Special Carbine [A34B]",zh:"卡賓槍",group:5},
Candidate{id:"weapon.1ea1a5f8",hash:0x1ea1a5f8,en:"Special Revolver [A5F8]",zh:"左輪手槍",group:5},
Candidate{id:"weapon.3a06d479",hash:0x3a06d479,en:"Sporting Sawed-Off [D479]",zh:"短管霰彈槍",group:5},
Candidate{id:"weapon.9fef19bc",hash:0x9fef19bc,en:"Sporting Shotgun [19BC]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.40a09237",hash:0x40a09237,en:"Sporting Sniper Rifle [9237]",zh:"狙擊步槍",group:5},
Candidate{id:"weapon.632318ec",hash:0x632318ec,en:"Stubby Shotgun [18EC]",zh:"霰彈槍",group:5},
Candidate{id:"weapon.3ae85d33",hash:0x3ae85d33,en:"Tactical Pistol [5D33]",zh:"手槍",group:5},
Candidate{id:"weapon.0e1e5fb9",hash:0x0e1e5fb9,en:"Tactical Rifle [5FB9]",zh:"步槍",group:5},
Candidate{id:"weapon.8b79a666",hash:0x8b79a666,en:"Tactical Rifle [A666]",zh:"步槍",group:5},
Candidate{id:"weapon.d61f5f2d",hash:0xd61f5f2d,en:"Tactical SMG [5F2D]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.7da48f3f",hash:0x7da48f3f,en:"Type 9 SMG [8F3F]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.ac7c117b",hash:0xac7c117b,en:"VF-G1 Assault Rifle [117B]",zh:"步槍",group:5},
Candidate{id:"weapon.4bef5d10",hash:0x4bef5d10,en:"VF5 SMG [5D10]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.7074ffef",hash:0x7074ffef,en:"VF5C SMG [FFEF]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.24784cf6",hash:0x24784cf6,en:"Vatra SMG [4CF6]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.f52b6b10",hash:0xf52b6b10,en:"Vom Feuer [6B10]",zh:"其他道具",group:5},
Candidate{id:"weapon.243a8090",hash:0x243a8090,en:"W-10 SMG [8090]",zh:"衝鋒槍",group:5},
Candidate{id:"weapon.7537da1a",hash:0x7537da1a,en:"W-14 Rifle [DA1A]",zh:"步槍",group:5},
Candidate{id:"weapon.2b9f448b",hash:0x2b9f448b,en:"W-22 Small Game Rifle [448B]",zh:"步槍",group:5},
Candidate{id:"weapon.f30b0622",hash:0xf30b0622,en:"WCR1 Compact Revolver [0622]",zh:"左輪手槍",group:5},
Candidate{id:"weapon.83b39584",hash:0x83b39584,en:"Wedge [9584]",zh:"挖起桿",group:5},
Candidate{id:"weapon.2e304df6",hash:0x2e304df6,en:"Wortham [4DF6]",zh:"其他道具",group:5},
Candidate{id:"weapon.4f9e6ace",hash:0x4f9e6ace,en:"Wrench [6ACE]",zh:"扳手",group:5},
Candidate{id:"weapon.e39ffe2c",hash:0xe39ffe2c,en:"Zhang Wu [FE2C]",zh:"其他道具",group:5},
];
static EXTRA: OnceLock<Vec<Item>> = OnceLock::new();
pub(crate) fn extra() -> Option<&'static [Item]> {
    EXTRA.get().map(Vec::as_slice)
}
pub fn publish(valid: &[u32]) {
    let _ = EXTRA.get_or_init(|| rows(valid));
}
pub(crate) fn rows(valid: &[u32]) -> Vec<Item> {
    let mut items = Vec::new();
    let mut group = None;
    for c in CANDIDATES.iter().filter(|c| valid.contains(&c.hash)) {
        if group != Some(c.group) {
            let (id, title) = GROUPS[c.group];
            items.push(Item::header(id, title));
            group = Some(c.group);
        }
        items.push(Item::new(
            c.id,
            c.en,
            "依給予位置放入隨身欄或掉落於地面",
            Kind::Action,
        ));
    }
    items
}
pub(crate) fn label(id: &str) -> Option<String> {
    let c = CANDIDATES.iter().find(|c| c.id == id)?;
    Some(format!("{}({})", c.zh, c.en))
}
pub(crate) fn alias(item: &Item, query: &str) -> bool {
    matches!(item.id, "weapon.f591e1d5" | "weapon.5bcc9b46")
        && "stun_gun_taser_tazer_shocker_電擊槍".contains(query)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_do_not_create_unverified_rows() {
        let mut hashes = std::collections::HashSet::new();
        for w in crate::catalog::WEAPONS {
            assert!(hashes.insert(w.hash));
        }
        assert_eq!(hashes.len(), 57);
        assert!(rows(&[]).is_empty());
        assert_eq!(rows(&[SHOCKER, SHOCKER, UNARMED]).len(), 2);
        let mut names = std::collections::HashSet::new();
        for c in CANDIDATES {
            assert_eq!(crate::tree::weapon_hash(c.id), Some(c.hash));
            assert!(hashes.insert(c.hash) && names.insert(c.en) && c.hash != UNARMED);
            assert!(label(c.id).unwrap().contains(c.zh));
        }
        assert_eq!(hashes.len(), 293);
    }
}
