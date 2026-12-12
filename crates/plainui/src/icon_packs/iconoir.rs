// iconoir icons (pinned upstream: https://github.com/iconoir-icons/iconoir, license: MIT).

pub const BLOB: &[u8] = include_bytes!("../../assets/icons/iconoir.blob");

/// (key `<style>/<name>`, byte offset, byte length), sorted by key.
pub const INDEX: &[(&str, u32, u32)] = &[
    ("regular/accessibility", 0, 686),
    ("regular/accessibility-sign", 686, 908),
    ("regular/accessibility-tech", 1594, 971),
    ("regular/activity", 2565, 233),
    ("regular/adobe-after-effects", 2798, 682),
    ("regular/adobe-illustrator", 3480, 683),
    ("regular/adobe-indesign", 4163, 639),
    ("regular/adobe-lightroom", 4802, 562),
    ("regular/adobe-photoshop", 5364, 812),
    ("regular/adobe-xd", 6176, 628),
    ("regular/african-tree", 6804, 554),
    ("regular/agile", 7358, 673),
    ("regular/air-conditioner", 8031, 1005),
    ("regular/airplane", 9036, 1019),
    ("regular/airplane-helix", 10055, 1502),
    ("regular/airplane-helix-45deg", 11557, 1850),
    ("regular/airplane-off", 13407, 1104),
    ("regular/airplane-rotation", 14511, 1587),
    ("regular/airplay", 16098, 479),
    ("regular/alarm", 16577, 602),
    ("regular/album", 17179, 526),
    ("regular/album-carousel", 17705, 591),
    ("regular/album-list", 18296, 625),
    ("regular/album-open", 18921, 762),
    ("regular/align-bottom-box", 19683, 974),
    ("regular/align-center", 20657, 493),
    ("regular/align-horizontal-centers", 21150, 379),
    ("regular/align-horizontal-spacing", 21529, 466),
    ("regular/align-justify", 21995, 487),
    ("regular/align-left", 22482, 493),
    ("regular/align-left-box", 22975, 1051),
    ("regular/align-right", 24026, 493),
    ("regular/align-right-box", 24519, 1037),
    ("regular/align-top-box", 25556, 938),
    ("regular/align-vertical-centers", 26494, 376),
    ("regular/align-vertical-spacing", 26870, 468),
    ("regular/angle-tool", 27338, 635),
    ("regular/antenna", 27973, 782),
    ("regular/antenna-off", 28755, 676),
    ("regular/antenna-signal", 29431, 868),
    ("regular/antenna-signal-tag", 30299, 919),
    ("regular/app-notification", 31218, 494),
    ("regular/app-store", 31712, 712),
    ("regular/app-window", 32424, 683),
    ("regular/apple", 33107, 758),
    ("regular/apple-half", 33865, 916),
    ("regular/apple-imac-2021", 34781, 433),
    ("regular/apple-imac-2021-side", 35214, 364),
    ("regular/apple-mac", 35578, 684),
    ("regular/apple-shortcuts", 36262, 679),
    ("regular/apple-swift", 36941, 1018),
    ("regular/apple-wallet", 37959, 580),
    ("regular/ar-tag", 38539, 715),
    ("regular/arc-3d", 39254, 699),
    ("regular/arc-3d-center-point", 39953, 840),
    ("regular/arcade", 40793, 1060),
    ("regular/archery", 41853, 480),
    ("regular/archery-match", 42333, 608),
    ("regular/archive", 42941, 676),
    ("regular/area-search", 43617, 1046),
    ("regular/arrow-archery", 44663, 366),
    ("regular/arrow-down", 45029, 249),
    ("regular/arrow-down-circle", 45278, 442),
    ("regular/arrow-down-left", 45720, 240),
    ("regular/arrow-down-left-circle", 45960, 483),
    ("regular/arrow-down-left-square", 46443, 508),
    ("regular/arrow-down-right", 46951, 257),
    ("regular/arrow-down-right-circle", 47208, 483),
    ("regular/arrow-down-right-square", 47691, 508),
    ("regular/arrow-down-tag", 48199, 439),
    ("regular/arrow-email-forward", 48638, 256),
    ("regular/arrow-enlarge-tag", 48894, 512),
    ("regular/arrow-left", 49406, 247),
    ("regular/arrow-left-circle", 49653, 440),
    ("regular/arrow-left-tag", 50093, 431),
    ("regular/arrow-reduce-tag", 50524, 537),
    ("regular/arrow-right", 51061, 249),
    ("regular/arrow-right-circle", 51310, 442),
    ("regular/arrow-right-tag", 51752, 431),
    ("regular/arrow-separate", 52183, 321),
    ("regular/arrow-separate-vertical", 52504, 321),
    ("regular/arrow-union", 52825, 321),
    ("regular/arrow-union-vertical", 53146, 321),
    ("regular/arrow-up", 53467, 247),
    ("regular/arrow-up-circle", 53714, 440),
    ("regular/arrow-up-left", 54154, 241),
    ("regular/arrow-up-left-circle", 54395, 483),
    ("regular/arrow-up-left-square", 54878, 508),
    ("regular/arrow-up-right", 55386, 265),
    ("regular/arrow-up-right-circle", 55651, 483),
    ("regular/arrow-up-right-square", 56134, 508),
    ("regular/arrow-up-tag", 56642, 439),
    ("regular/arrows-up-from-line", 57081, 438),
    ("regular/asana", 57519, 770),
    ("regular/asterisk", 58289, 448),
    ("regular/at-sign", 58737, 672),
    ("regular/at-sign-circle", 59409, 887),
    ("regular/atom", 60296, 1022),
    ("regular/attachment", 61318, 825),
    ("regular/augmented-reality", 62143, 743),
    ("regular/auto-flash", 62886, 397),
    ("regular/avi-format", 63283, 757),
    ("regular/axes", 64040, 640),
    ("regular/backward-15-seconds", 64680, 747),
    ("regular/badge-check", 65427, 1316),
    ("regular/bag", 66743, 511),
    ("regular/balcony", 67254, 924),
    ("regular/bank", 68178, 794),
    ("regular/barcode", 68972, 804),
    ("regular/basketball", 69776, 967),
    ("regular/basketball-field", 70743, 811),
    ("regular/bathroom", 71554, 861),
    ("regular/battery-25", 72415, 579),
    ("regular/battery-50", 72994, 582),
    ("regular/battery-75", 73576, 584),
    ("regular/battery-charging", 74160, 507),
    ("regular/battery-empty", 74667, 391),
    ("regular/battery-full", 75058, 584),
    ("regular/battery-indicator", 75642, 599),
    ("regular/battery-slash", 76241, 499),
    ("regular/battery-warning", 76740, 597),
    ("regular/bbq", 77337, 1196),
    ("regular/beach-bag", 78533, 628),
    ("regular/bed", 79161, 522),
    ("regular/bed-ready", 79683, 595),
    ("regular/behance", 80278, 820),
    ("regular/behance-tag", 81098, 1038),
    ("regular/bell", 82136, 682),
    ("regular/bell-notification", 82818, 843),
    ("regular/bell-off", 83661, 868),
    ("regular/bicycle", 84529, 916),
    ("regular/bin", 85445, 662),
    ("regular/bin-full", 86107, 786),
    ("regular/bin-half", 86893, 1032),
    ("regular/bin-minus-in", 87925, 772),
    ("regular/bin-plus-in", 88697, 811),
    ("regular/binocular", 89508, 945),
    ("regular/birthday-cake", 90453, 1143),
    ("regular/bishop", 91596, 943),
    ("regular/bitbucket", 92539, 720),
    ("regular/bitcoin-circle", 93259, 813),
    ("regular/bitcoin-rotate-out", 94072, 1216),
    ("regular/bluetooth", 95288, 254),
    ("regular/bluetooth-tag", 95542, 423),
    ("regular/bold", 95965, 445),
    ("regular/bold-square", 96410, 592),
    ("regular/bonfire", 97002, 814),
    ("regular/book", 97816, 608),
    ("regular/book-lock", 98424, 833),
    ("regular/book-stack", 99257, 819),
    ("regular/bookmark", 100076, 340),
    ("regular/bookmark-book", 100416, 647),
    ("regular/bookmark-circle", 101063, 539),
    ("regular/border-bl", 101602, 953),
    ("regular/border-bottom", 102555, 1470),
    ("regular/border-br", 104025, 971),
    ("regular/border-inner", 104996, 1495),
    ("regular/border-left", 106491, 1476),
    ("regular/border-out", 107967, 900),
    ("regular/border-right", 108867, 1514),
    ("regular/border-tl", 110381, 956),
    ("regular/border-top", 111337, 1476),
    ("regular/border-tr", 112813, 992),
    ("regular/bounce-left", 113805, 444),
    ("regular/bounce-right", 114249, 451),
    ("regular/bowling-ball", 114700, 998),
    ("regular/box", 115698, 468),
    ("regular/box-3d-center", 116166, 1326),
    ("regular/box-3d-point", 117492, 1052),
    ("regular/box-3d-three-points", 118544, 1478),
    ("regular/box-iso", 120022, 932),
    ("regular/boxing-glove", 120954, 801),
    ("regular/brain", 121755, 2018),
    ("regular/brain-electricity", 123773, 1919),
    ("regular/brain-research", 125692, 2164),
    ("regular/brain-warning", 127856, 2099),
    ("regular/bread-slice", 129955, 522),
    ("regular/bridge-3d", 130477, 868),
    ("regular/bridge-surface", 131345, 898),
    ("regular/bright-crown", 132243, 1014),
    ("regular/bright-star", 133257, 1357),
    ("regular/brightness", 134614, 761),
    ("regular/brightness-window", 135375, 1099),
    ("regular/bubble-download", 136474, 538),
    ("regular/bubble-income", 137012, 539),
    ("regular/bubble-outcome", 137551, 539),
    ("regular/bubble-search", 138090, 776),
    ("regular/bubble-star", 138866, 921),
    ("regular/bubble-upload", 139787, 538),
    ("regular/bubble-warning", 140325, 626),
    ("regular/bubble-xmark", 140951, 639),
    ("regular/bug", 141590, 1016),
    ("regular/building", 142606, 1014),
    ("regular/bus", 143620, 1022),
    ("regular/bus-green", 144642, 1182),
    ("regular/bus-stop", 145824, 987),
    ("regular/c-square", 146811, 577),
    ("regular/cable-tag", 147388, 412),
    ("regular/calculator", 147800, 888),
    ("regular/calendar", 148688, 629),
    ("regular/calendar-arrow-down", 149317, 717),
    ("regular/calendar-arrow-up", 150034, 717),
    ("regular/calendar-check", 150751, 702),
    ("regular/calendar-minus", 151453, 698),
    ("regular/calendar-plus", 152151, 745),
    ("regular/calendar-rotate", 152896, 1264),
    ("regular/calendar-xmark", 154160, 792),
    ("regular/camera", 154952, 687),
    ("regular/candlestick-chart", 155639, 1343),
    ("regular/car", 156982, 849),
    ("regular/card-lock", 157831, 684),
    ("regular/card-no-access", 158515, 658),
    ("regular/card-reader", 159173, 492),
    ("regular/card-shield", 159665, 654),
    ("regular/card-wallet", 160319, 709),
    ("regular/cart", 161028, 881),
    ("regular/cart-alt", 161909, 1042),
    ("regular/cart-minus", 162951, 641),
    ("regular/cart-plus", 163592, 687),
    ("regular/cash", 164279, 749),
    ("regular/cell-2x2", 165028, 537),
    ("regular/cellar", 165565, 650),
    ("regular/center-align", 166215, 1898),
    ("regular/chat-bubble", 168113, 1116),
    ("regular/chat-bubble-check", 169229, 481),
    ("regular/chat-bubble-empty", 169710, 381),
    ("regular/chat-bubble-question", 170091, 632),
    ("regular/chat-bubble-translate", 170723, 715),
    ("regular/chat-bubble-warning", 171438, 581),
    ("regular/chat-bubble-xmark", 172019, 544),
    ("regular/chat-lines", 172563, 581),
    ("regular/chat-minus-in", 173144, 478),
    ("regular/chat-plus-in", 173622, 498),
    ("regular/check", 174120, 222),
    ("regular/check-circle", 174342, 425),
    ("regular/check-square", 174767, 422),
    ("regular/chocolate", 175189, 538),
    ("regular/chromecast", 175727, 619),
    ("regular/chromecast-active", 176346, 1066),
    ("regular/church", 177412, 959),
    ("regular/church-side", 178371, 991),
    ("regular/cigarette-slash", 179362, 819),
    ("regular/cinema-old", 180181, 1117),
    ("regular/circle", 181298, 320),
    ("regular/circle-spark", 181618, 489),
    ("regular/city", 182107, 1090),
    ("regular/clipboard-check", 183197, 795),
    ("regular/clock", 183992, 420),
    ("regular/clock-rotate-right", 184412, 567),
    ("regular/closed-captions-tag", 184979, 781),
    ("regular/closet", 185760, 522),
    ("regular/cloud", 186282, 309),
    ("regular/cloud-bookmark", 186591, 468),
    ("regular/cloud-check", 187059, 453),
    ("regular/cloud-desync", 187512, 1006),
    ("regular/cloud-download", 188518, 476),
    ("regular/cloud-square", 188994, 560),
    ("regular/cloud-sunny", 189554, 971),
    ("regular/cloud-sync", 190525, 1006),
    ("regular/cloud-upload", 191531, 476),
    ("regular/cloud-xmark", 192007, 502),
    ("regular/code", 192509, 435),
    ("regular/code-brackets", 192944, 711),
    ("regular/code-brackets-square", 193655, 1037),
    ("regular/codepen", 194692, 709),
    ("regular/coffee-cup", 195401, 807),
    ("regular/coin-slash", 196208, 1153),
    ("regular/coins", 197361, 1386),
    ("regular/coins-swap", 198747, 847),
    ("regular/collage-frame", 199594, 444),
    ("regular/collapse", 200038, 556),
    ("regular/color-filter", 200594, 764),
    ("regular/color-picker", 201358, 924),
    ("regular/color-wheel", 202282, 1336),
    ("regular/combine", 203618, 566),
    ("regular/commodity", 204184, 949),
    ("regular/community", 205133, 1108),
    ("regular/comp-align-bottom", 206241, 376),
    ("regular/comp-align-left", 206617, 375),
    ("regular/comp-align-right", 206992, 376),
    ("regular/comp-align-top", 207368, 374),
    ("regular/compact-disc", 207742, 516),
    ("regular/compass", 208258, 485),
    ("regular/component", 208743, 1342),
    ("regular/compress", 210085, 442),
    ("regular/compress-lines", 210527, 537),
    ("regular/computer", 211064, 506),
    ("regular/constrained-surface", 211570, 1765),
    ("regular/consumable", 213335, 954),
    ("regular/contactless", 214289, 575),
    ("regular/control-slider", 214864, 504),
    ("regular/cookie", 215368, 1259),
    ("regular/cooling-square", 216627, 511),
    ("regular/copy", 217138, 531),
    ("regular/copyright", 217669, 549),
    ("regular/corner-bottom-left", 218218, 1495),
    ("regular/corner-bottom-right", 219713, 1461),
    ("regular/corner-top-left", 221174, 1380),
    ("regular/corner-top-right", 222554, 1446),
    ("regular/cpu", 224000, 1654),
    ("regular/cpu-warning", 225654, 1516),
    ("regular/cracked-egg", 227170, 431),
    ("regular/creative-commons", 227601, 786),
    ("regular/credit-card", 228387, 336),
    ("regular/credit-card-slash", 228723, 614),
    ("regular/credit-cards", 229337, 573),
    ("regular/crib", 229910, 1171),
    ("regular/crop", 231081, 310),
    ("regular/crop-rotate-bl", 231391, 785),
    ("regular/crop-rotate-br", 232176, 785),
    ("regular/crop-rotate-tl", 232961, 785),
    ("regular/crop-rotate-tr", 233746, 785),
    ("regular/crown", 234531, 257),
    ("regular/crown-circle", 234788, 468),
    ("regular/css3", 235256, 475),
    ("regular/cube", 235731, 839),
    ("regular/cube-bandage", 236570, 1407),
    ("regular/cube-cut-with-curve", 237977, 1104),
    ("regular/cube-dots", 239081, 1108),
    ("regular/cube-hole", 240189, 997),
    ("regular/cube-replace-face", 241186, 890),
    ("regular/cube-scan", 242076, 1090),
    ("regular/cursor-pointer", 243166, 440),
    ("regular/curve-array", 243606, 924),
    ("regular/cut", 244530, 822),
    ("regular/cutlery", 245352, 721),
    ("regular/cycling", 246073, 868),
    ("regular/cylinder", 246941, 512),
    ("regular/dash-flag", 247453, 479),
    ("regular/dashboard", 247932, 768),
    ("regular/dashboard-dots", 248700, 1375),
    ("regular/dashboard-speed", 250075, 1111),
    ("regular/data-transfer-both", 251186, 346),
    ("regular/data-transfer-check", 251532, 447),
    ("regular/data-transfer-down", 251979, 536),
    ("regular/data-transfer-up", 252515, 530),
    ("regular/data-transfer-warning", 253045, 731),
    ("regular/database", 253776, 438),
    ("regular/database-backup", 254214, 1303),
    ("regular/database-check", 255517, 602),
    ("regular/database-export", 256119, 617),
    ("regular/database-monitor", 256736, 644),
    ("regular/database-restore", 257380, 617),
    ("regular/database-script", 257997, 506),
    ("regular/database-script-minus", 258503, 580),
    ("regular/database-script-plus", 259083, 632),
    ("regular/database-search", 259715, 860),
    ("regular/database-settings", 260575, 1016),
    ("regular/database-star", 261591, 990),
    ("regular/database-stats", 262581, 705),
    ("regular/database-tag", 263286, 747),
    ("regular/database-warning", 264033, 702),
    ("regular/database-xmark", 264735, 708),
    ("regular/de-compress", 265443, 442),
    ("regular/delivery", 265885, 501),
    ("regular/delivery-truck", 266386, 1160),
    ("regular/depth", 267546, 1101),
    ("regular/design-nib", 268647, 1186),
    ("regular/design-pencil", 269833, 613),
    ("regular/desk", 270446, 872),
    ("regular/developer", 271318, 786),
    ("regular/dew-point", 272104, 1288),
    ("regular/dialpad", 273392, 2409),
    ("regular/diameter", 275801, 508),
    ("regular/dice-five", 276309, 1444),
    ("regular/dice-four", 277753, 1195),
    ("regular/dice-one", 278948, 548),
    ("regular/dice-six", 279496, 1672),
    ("regular/dice-three", 281168, 996),
    ("regular/dice-two", 282164, 747),
    ("regular/dimmer-switch", 282911, 639),
    ("regular/director-chair", 283550, 727),
    ("regular/discord", 284277, 1086),
    ("regular/dishwasher", 285363, 948),
    ("regular/display-4k", 286311, 610),
    ("regular/divide", 286921, 675),
    ("regular/divide-three", 287596, 940),
    ("regular/dna", 288536, 752),
    ("regular/dns", 289288, 1259),
    ("regular/doc-magnifying-glass", 290547, 850),
    ("regular/doc-magnifying-glass-in", 291397, 913),
    ("regular/doc-star", 292310, 993),
    ("regular/doc-star-in", 293303, 1027),
    ("regular/dogecoin-circle", 294330, 635),
    ("regular/dogecoin-rotate-out", 294965, 1038),
    ("regular/dollar", 296003, 502),
    ("regular/dollar-circle", 296505, 637),
    ("regular/domotic-warning", 297142, 627),
    ("regular/donate", 297769, 1627),
    ("regular/dot-arrow-down", 299396, 434),
    ("regular/dot-arrow-left", 299830, 436),
    ("regular/dot-arrow-right", 300266, 431),
    ("regular/dot-arrow-up", 300697, 439),
    ("regular/dots-grid-3x3", 301136, 2206),
    ("regular/double-check", 303342, 464),
    ("regular/download", 303806, 340),
    ("regular/download-circle", 304146, 534),
    ("regular/download-data-window", 304680, 804),
    ("regular/download-square", 305484, 533),
    ("regular/drag", 306017, 560),
    ("regular/drag-hand-gesture", 306577, 1618),
    ("regular/drawer", 308195, 988),
    ("regular/dribbble", 309183, 729),
    ("regular/drone", 309912, 1707),
    ("regular/drone-charge-full", 311619, 1885),
    ("regular/drone-charge-half", 313504, 1793),
    ("regular/drone-charge-low", 315297, 1701),
    ("regular/drone-check", 316998, 1573),
    ("regular/drone-landing", 318571, 1598),
    ("regular/drone-refresh", 320169, 1990),
    ("regular/drone-take-off", 322159, 1598),
    ("regular/drone-xmark", 323757, 1663),
    ("regular/droplet", 325420, 263),
    ("regular/droplet-check", 325683, 533),
    ("regular/droplet-half", 326216, 316),
    ("regular/droplet-snow-flake-in", 326532, 459),
    ("regular/ease-curve-control-points", 326991, 816),
    ("regular/ease-in", 327807, 228),
    ("regular/ease-in-control-point", 328035, 531),
    ("regular/ease-in-out", 328566, 228),
    ("regular/ease-out", 328794, 227),
    ("regular/ease-out-control-point", 329021, 512),
    ("regular/ecology-book", 329533, 983),
    ("regular/edit", 330516, 569),
    ("regular/edit-pencil", 331085, 617),
    ("regular/egg", 331702, 320),
    ("regular/eject", 332022, 946),
    ("regular/electronics-chip", 332968, 1281),
    ("regular/electronics-transistor", 334249, 353),
    ("regular/elevator", 334602, 642),
    ("regular/ellipse-3d", 335244, 755),
    ("regular/ellipse-3d-three-points", 335999, 1290),
    ("regular/emoji", 337289, 901),
    ("regular/emoji-ball", 338190, 342),
    ("regular/emoji-blink-left", 338532, 693),
    ("regular/emoji-blink-right", 339225, 686),
    ("regular/emoji-look-down", 339911, 784),
    ("regular/emoji-look-left", 340695, 591),
    ("regular/emoji-look-right", 341286, 604),
    ("regular/emoji-look-up", 341890, 766),
    ("regular/emoji-puzzled", 342656, 1134),
    ("regular/emoji-quite", 343790, 765),
    ("regular/emoji-really", 344555, 342),
    ("regular/emoji-sad", 344897, 901),
    ("regular/emoji-satisfied", 345798, 478),
    ("regular/emoji-sing-left", 346276, 953),
    ("regular/emoji-sing-left-note", 347229, 1357),
    ("regular/emoji-sing-right", 348586, 1396),
    ("regular/emoji-sing-right-note", 349982, 1384),
    ("regular/emoji-surprise", 351366, 979),
    ("regular/emoji-surprise-alt", 352345, 959),
    ("regular/emoji-talking-angry", 353304, 400),
    ("regular/emoji-talking-happy", 353704, 400),
    ("regular/emoji-think-left", 354104, 764),
    ("regular/emoji-think-right", 354868, 766),
    ("regular/empty-page", 355634, 538),
    ("regular/energy-usage-window", 356172, 797),
    ("regular/enlarge", 356969, 340),
    ("regular/erase", 357309, 712),
    ("regular/ethereum-circle", 358021, 475),
    ("regular/ethereum-rotate-out", 358496, 878),
    ("regular/euro", 359374, 525),
    ("regular/euro-square", 359899, 724),
    ("regular/ev-charge", 360623, 674),
    ("regular/ev-charge-alt", 361297, 847),
    ("regular/ev-plug", 362144, 591),
    ("regular/ev-plug-charging", 362735, 705),
    ("regular/ev-plug-xmark", 363440, 798),
    ("regular/ev-station", 364238, 624),
    ("regular/ev-tag", 364862, 595),
    ("regular/exclude", 365457, 896),
    ("regular/expand", 366353, 556),
    ("regular/expand-lines", 366909, 535),
    ("regular/extrude", 367444, 953),
    ("regular/eye", 368397, 430),
    ("regular/eye-closed", 368827, 538),
    ("regular/f-square", 369365, 534),
    ("regular/face-3d-draft", 369899, 1037),
    ("regular/face-id", 370936, 1009),
    ("regular/facebook", 371945, 400),
    ("regular/facebook-tag", 372345, 550),
    ("regular/facetime", 372895, 702),
    ("regular/farm", 373597, 538),
    ("regular/fast-arrow-down", 374135, 322),
    ("regular/fast-arrow-down-square", 374457, 531),
    ("regular/fast-arrow-left", 374988, 323),
    ("regular/fast-arrow-left-square", 375311, 532),
    ("regular/fast-arrow-right", 375843, 322),
    ("regular/fast-arrow-right-square", 376165, 527),
    ("regular/fast-arrow-up", 376692, 323),
    ("regular/fast-arrow-up-square", 377015, 532),
    ("regular/fast-down-circle", 377547, 534),
    ("regular/fast-left-circle", 378081, 535),
    ("regular/fast-right-circle", 378616, 530),
    ("regular/fast-up-circle", 379146, 535),
    ("regular/favourite-book", 379681, 1009),
    ("regular/favourite-window", 380690, 1148),
    ("regular/female", 381838, 354),
    ("regular/figma", 382192, 2111),
    ("regular/file-not-found", 384303, 879),
    ("regular/fill-color", 385182, 849),
    ("regular/fillet-3d", 386031, 517),
    ("regular/filter", 386548, 677),
    ("regular/filter-alt", 387225, 568),
    ("regular/filter-list", 387793, 403),
    ("regular/filter-list-circle", 388196, 601),
    ("regular/finder", 388797, 796),
    ("regular/fingerprint", 389593, 1176),
    ("regular/fingerprint-check-circle", 390769, 860),
    ("regular/fingerprint-circle", 391629, 739),
    ("regular/fingerprint-lock-circle", 392368, 1160),
    ("regular/fingerprint-scan", 393528, 915),
    ("regular/fingerprint-square", 394443, 764),
    ("regular/fingerprint-window", 395207, 1101),
    ("regular/fingerprint-xmark-circle", 396308, 954),
    ("regular/fire-flame", 397262, 506),
    ("regular/fish", 397768, 673),
    ("regular/fishing", 398441, 368),
    ("regular/flare", 398809, 712),
    ("regular/flash", 399521, 236),
    ("regular/flash-off", 399757, 369),
    ("regular/flask", 400126, 874),
    ("regular/flip", 401000, 732),
    ("regular/flip-reverse", 401732, 725),
    ("regular/floppy-disk", 402457, 696),
    ("regular/floppy-disk-arrow-in", 403153, 950),
    ("regular/floppy-disk-arrow-out", 404103, 891),
    ("regular/flower", 404994, 2404),
    ("regular/fog", 407398, 629),
    ("regular/folder", 408027, 463),
    ("regular/folder-minus", 408490, 637),
    ("regular/folder-plus", 409127, 656),
    ("regular/folder-settings", 409783, 1179),
    ("regular/folder-warning", 410962, 709),
    ("regular/font-question", 411671, 651),
    ("regular/football", 412322, 714),
    ("regular/football-ball", 413036, 1015),
    ("regular/forward", 414051, 653),
    ("regular/forward-15-seconds", 414704, 749),
    ("regular/forward-message", 415453, 551),
    ("regular/frame", 416004, 2391),
    ("regular/frame-alt", 418395, 707),
    ("regular/frame-alt-empty", 419102, 496),
    ("regular/frame-minus-in", 419598, 1311),
    ("regular/frame-plus-in", 420909, 1337),
    ("regular/frame-select", 422246, 1632),
    ("regular/frame-simple", 423878, 1219),
    ("regular/frame-tool", 425097, 405),
    ("regular/fridge", 425502, 520),
    ("regular/fx", 426022, 440),
    ("regular/fx-tag", 426462, 633),
    ("regular/gamepad", 427095, 1467),
    ("regular/garage", 428562, 308),
    ("regular/gas", 428870, 459),
    ("regular/gas-tank", 429329, 920),
    ("regular/gas-tank-droplet", 430249, 1073),
    ("regular/gif-format", 431322, 792),
    ("regular/gift", 432114, 1110),
    ("regular/git", 433224, 1606),
    ("regular/git-branch", 434830, 715),
    ("regular/git-cherry-pick-commit", 435545, 668),
    ("regular/git-commit", 436213, 505),
    ("regular/git-compare", 436718, 965),
    ("regular/git-fork", 437683, 919),
    ("regular/git-merge", 438602, 714),
    ("regular/git-pull-request", 439316, 1033),
    ("regular/git-pull-request-closed", 440349, 906),
    ("regular/github", 441255, 949),
    ("regular/github-circle", 442204, 1157),
    ("regular/gitlab-full", 443361, 721),
    ("regular/glass-empty", 444082, 759),
    ("regular/glass-fragile", 444841, 599),
    ("regular/glass-half", 445440, 942),
    ("regular/glass-half-alt", 446382, 970),
    ("regular/glasses", 447352, 629),
    ("regular/globe", 447981, 814),
    ("regular/golf", 448795, 542),
    ("regular/google", 449337, 533),
    ("regular/google-circle", 449870, 526),
    ("regular/google-docs", 450396, 611),
    ("regular/google-drive", 451007, 405),
    ("regular/google-drive-check", 451412, 477),
    ("regular/google-drive-sync", 451889, 1023),
    ("regular/google-drive-warning", 452912, 577),
    ("regular/google-home", 453489, 744),
    ("regular/google-one", 454233, 651),
    ("regular/gps", 454884, 804),
    ("regular/graduation-cap", 455688, 857),
    ("regular/graph-down", 456545, 326),
    ("regular/graph-up", 456871, 327),
    ("regular/grid-minus", 457198, 814),
    ("regular/grid-plus", 458012, 853),
    ("regular/grid-xmark", 458865, 893),
    ("regular/group", 459758, 760),
    ("regular/gym", 460518, 1099),
    ("regular/h-square", 461617, 479),
    ("regular/half-cookie", 462096, 1645),
    ("regular/half-moon", 463741, 366),
    ("regular/hammer", 464107, 621),
    ("regular/hand-brake", 464728, 731),
    ("regular/hand-card", 465459, 729),
    ("regular/hand-cash", 466188, 1051),
    ("regular/hand-contactless", 467239, 876),
    ("regular/handbag", 468115, 421),
    ("regular/hard-drive", 468536, 584),
    ("regular/hashtag", 469120, 400),
    ("regular/hat", 469520, 381),
    ("regular/hd", 469901, 384),
    ("regular/hd-display", 470285, 572),
    ("regular/hdr", 470857, 674),
    ("regular/headset", 471531, 723),
    ("regular/headset-bolt", 472254, 831),
    ("regular/headset-help", 473085, 919),
    ("regular/headset-warning", 474004, 922),
    ("regular/health-shield", 474926, 641),
    ("regular/healthcare", 475567, 1333),
    ("regular/heart", 476900, 593),
    ("regular/heart-arrow-down", 477493, 835),
    ("regular/heating-square", 478328, 805),
    ("regular/heavy-rain", 479133, 628),
    ("regular/help-circle", 479761, 571),
    ("regular/help-square", 480332, 568),
    ("regular/heptagon", 480900, 656),
    ("regular/hexagon", 481556, 570),
    ("regular/hexagon-dice", 482126, 1218),
    ("regular/hexagon-plus", 483344, 687),
    ("regular/historic-shield", 484031, 443),
    ("regular/historic-shield-alt", 484474, 631),
    ("regular/home", 485105, 430),
    ("regular/home-alt", 485535, 584),
    ("regular/home-alt-slim", 486119, 522),
    ("regular/home-alt-slim-horiz", 486641, 522),
    ("regular/home-hospital", 487163, 553),
    ("regular/home-sale", 487716, 831),
    ("regular/home-secure", 488547, 725),
    ("regular/home-shield", 489272, 768),
    ("regular/home-simple", 490040, 532),
    ("regular/home-simple-door", 490572, 519),
    ("regular/home-table", 491091, 496),
    ("regular/home-temperature-in", 491587, 908),
    ("regular/home-temperature-out", 492495, 988),
    ("regular/home-user", 493483, 549),
    ("regular/horiz-distribution-left", 494032, 480),
    ("regular/horiz-distribution-right", 494512, 485),
    ("regular/horizontal-merge", 494997, 555),
    ("regular/horizontal-split", 495552, 553),
    ("regular/hospital", 496105, 1217),
    ("regular/hospital-circle", 497322, 468),
    ("regular/hot-air-balloon", 497790, 781),
    ("regular/hourglass", 498571, 524),
    ("regular/house-rooms", 499095, 908),
    ("regular/html5", 500003, 390),
    ("regular/ice-cream", 500393, 599),
    ("regular/iconoir", 500992, 527),
    ("regular/import", 501519, 400),
    ("regular/inclination", 501919, 384),
    ("regular/industry", 502303, 567),
    ("regular/infinite", 502870, 583),
    ("regular/info-circle", 503453, 521),
    ("regular/input-field", 503974, 464),
    ("regular/input-output", 504438, 430),
    ("regular/input-search", 504868, 580),
    ("regular/instagram", 505448, 602),
    ("regular/internet", 506050, 1087),
    ("regular/intersect", 507137, 1356),
    ("regular/intersect-alt", 508493, 1908),
    ("regular/ios-settings", 510401, 1051),
    ("regular/ip-address-tag", 511452, 636),
    ("regular/iris-scan", 512088, 912),
    ("regular/italic", 513000, 261),
    ("regular/italic-square", 513261, 454),
    ("regular/jellyfish", 513715, 1158),
    ("regular/journal", 514873, 817),
    ("regular/journal-page", 515690, 1010),
    ("regular/jpeg-format", 516700, 917),
    ("regular/jpg-format", 517617, 728),
    ("regular/kanban-board", 518345, 718),
    ("regular/key", 519063, 422),
    ("regular/key-back", 519485, 425),
    ("regular/key-command", 519910, 798),
    ("regular/key-minus", 520708, 682),
    ("regular/key-plus", 521390, 721),
    ("regular/key-xmark", 522111, 763),
    ("regular/keyframe", 522874, 471),
    ("regular/keyframe-align-center", 523345, 844),
    ("regular/keyframe-align-horizontal", 524189, 662),
    ("regular/keyframe-align-vertical", 524851, 662),
    ("regular/keyframe-minus", 525513, 570),
    ("regular/keyframe-minus-in", 526083, 565),
    ("regular/keyframe-plus", 526648, 589),
    ("regular/keyframe-plus-in", 527237, 588),
    ("regular/keyframe-position", 527825, 588),
    ("regular/keyframes", 528413, 787),
    ("regular/keyframes-couple", 529200, 768),
    ("regular/keyframes-minus", 529968, 818),
    ("regular/keyframes-plus", 530786, 838),
    ("regular/label", 531624, 417),
    ("regular/lamp", 532041, 275),
    ("regular/language", 532316, 843),
    ("regular/laptop", 533159, 506),
    ("regular/laptop-charging", 533665, 618),
    ("regular/laptop-dev-mode", 534283, 684),
    ("regular/laptop-fix", 534967, 1143),
    ("regular/laptop-warning", 536110, 702),
    ("regular/layout-left", 536812, 449),
    ("regular/layout-right", 537261, 457),
    ("regular/leaderboard", 537718, 783),
    ("regular/leaderboard-star", 538501, 1179),
    ("regular/leaf", 539680, 554),
    ("regular/learning", 540234, 983),
    ("regular/lens", 541217, 596),
    ("regular/lens-plus", 541813, 763),
    ("regular/lifebelt", 542576, 939),
    ("regular/light-bulb", 543515, 623),
    ("regular/light-bulb-off", 544138, 809),
    ("regular/light-bulb-on", 544947, 1002),
    ("regular/line-space", 545949, 529),
    ("regular/linear", 546478, 217),
    ("regular/link", 546695, 714),
    ("regular/link-slash", 547409, 902),
    ("regular/link-xmark", 548311, 967),
    ("regular/linkedin", 549278, 666),
    ("regular/linux", 549944, 1224),
    ("regular/list", 551168, 715),
    ("regular/list-select", 551883, 733),
    ("regular/litecoin-circle", 552616, 524),
    ("regular/litecoin-rotate-out", 553140, 927),
    ("regular/lock", 554067, 412),
    ("regular/lock-slash", 554479, 790),
    ("regular/lock-square", 555269, 642),
    ("regular/loft-3d", 555911, 507),
    ("regular/log-in", 556418, 444),
    ("regular/log-no-access", 556862, 657),
    ("regular/log-out", 557519, 444),
    ("regular/long-arrow-down-left", 557963, 387),
    ("regular/long-arrow-down-right", 558350, 387),
    ("regular/long-arrow-left-down", 558737, 350),
    ("regular/long-arrow-left-up", 559087, 350),
    ("regular/long-arrow-right-down", 559437, 359),
    ("regular/long-arrow-right-up", 559796, 359),
    ("regular/long-arrow-up-left", 560155, 389),
    ("regular/long-arrow-up-right", 560544, 394),
    ("regular/lot-of-cash", 560938, 938),
    ("regular/lullaby", 561876, 590),
    ("regular/mac-control-key", 562466, 399),
    ("regular/mac-dock", 562865, 1231),
    ("regular/mac-option-key", 564096, 517),
    ("regular/mac-os-window", 564613, 666),
    ("regular/magic-wand", 565279, 543),
    ("regular/magnet", 565822, 653),
    ("regular/magnet-energy", 566475, 904),
    ("regular/mail", 567379, 399),
    ("regular/mail-in", 567778, 489),
    ("regular/mail-open", 568267, 508),
    ("regular/mail-out", 568775, 489),
    ("regular/male", 569264, 414),
    ("regular/map", 569678, 478),
    ("regular/map-pin", 570156, 501),
    ("regular/map-pin-minus", 570657, 586),
    ("regular/map-pin-plus", 571243, 610),
    ("regular/map-pin-xmark", 571853, 682),
    ("regular/map-xmark", 572535, 799),
    ("regular/maps-arrow", 573334, 480),
    ("regular/maps-arrow-diagonal", 573814, 478),
    ("regular/maps-arrow-xmark", 574292, 630),
    ("regular/maps-go-straight", 574922, 592),
    ("regular/maps-turn-back", 575514, 798),
    ("regular/maps-turn-left", 576312, 707),
    ("regular/maps-turn-right", 577019, 716),
    ("regular/mask-square", 577735, 664),
    ("regular/mastercard-card", 578399, 798),
    ("regular/mastodon", 579197, 732),
    ("regular/math-book", 579929, 821),
    ("regular/maximize", 580750, 496),
    ("regular/medal", 581246, 404),
    ("regular/medal-1st", 581650, 510),
    ("regular/media-image", 582160, 645),
    ("regular/media-image-folder", 582805, 876),
    ("regular/media-image-list", 583681, 789),
    ("regular/media-image-plus", 584470, 735),
    ("regular/media-image-xmark", 585205, 788),
    ("regular/media-video", 585993, 612),
    ("regular/media-video-folder", 586605, 926),
    ("regular/media-video-list", 587531, 738),
    ("regular/media-video-plus", 588269, 698),
    ("regular/media-video-xmark", 588967, 750),
    ("regular/medium", 589717, 715),
    ("regular/megaphone", 590432, 541),
    ("regular/menu", 590973, 396),
    ("regular/menu-scale", 591369, 396),
    ("regular/message", 591765, 379),
    ("regular/message-alert", 592144, 575),
    ("regular/message-text", 592719, 565),
    ("regular/meter-arrow-down-right", 593284, 673),
    ("regular/metro", 593957, 1296),
    ("regular/microphone", 595253, 476),
    ("regular/microphone-check", 595729, 585),
    ("regular/microphone-minus", 596314, 582),
    ("regular/microphone-mute", 596896, 663),
    ("regular/microphone-plus", 597559, 621),
    ("regular/microphone-speaking", 598180, 585),
    ("regular/microphone-warning", 598765, 677),
    ("regular/microscope", 599442, 941),
    ("regular/minus", 600383, 215),
    ("regular/minus-circle", 600598, 411),
    ("regular/minus-hexagon", 601009, 664),
    ("regular/minus-square", 601673, 439),
    ("regular/minus-square-dashed", 602112, 956),
    ("regular/mirror", 603068, 517),
    ("regular/mobile-dev-mode", 603585, 706),
    ("regular/mobile-fingerprint", 604291, 833),
    ("regular/mobile-voice", 605124, 884),
    ("regular/modern-tv", 606008, 411),
    ("regular/modern-tv-4k", 606419, 704),
    ("regular/money-square", 607123, 634),
    ("regular/moon-sat", 607757, 886),
    ("regular/more-horiz", 608643, 859),
    ("regular/more-horiz-circle", 609502, 1055),
    ("regular/more-vert", 610557, 859),
    ("regular/more-vert-circle", 611416, 1055),
    ("regular/motorcycle", 612471, 958),
    ("regular/mouse-button-left", 613429, 402),
    ("regular/mouse-button-right", 613831, 401),
    ("regular/mouse-scroll-wheel", 614232, 1595),
    ("regular/movie", 615827, 1025),
    ("regular/mpeg-format", 616852, 939),
    ("regular/multi-bubble", 617791, 664),
    ("regular/multi-mac-os-window", 618455, 1075),
    ("regular/multi-window", 619530, 629),
    ("regular/multiple-pages", 620159, 927),
    ("regular/multiple-pages-empty", 621086, 642),
    ("regular/multiple-pages-minus", 621728, 720),
    ("regular/multiple-pages-plus", 622448, 759),
    ("regular/multiple-pages-xmark", 623207, 801),
    ("regular/music-double-note", 624008, 585),
    ("regular/music-double-note-plus", 624593, 810),
    ("regular/music-note", 625403, 333),
    ("regular/music-note-plus", 625736, 444),
    ("regular/n-square", 626180, 449),
    ("regular/nav-arrow-down", 626629, 222),
    ("regular/nav-arrow-left", 626851, 223),
    ("regular/nav-arrow-right", 627074, 222),
    ("regular/nav-arrow-up", 627296, 223),
    ("regular/navigator", 627519, 511),
    ("regular/navigator-alt", 628030, 515),
    ("regular/neighbourhood", 628545, 1238),
    ("regular/network", 629783, 613),
    ("regular/network-left", 630396, 705),
    ("regular/network-reverse", 631101, 678),
    ("regular/network-right", 631779, 683),
    ("regular/new-tab", 632462, 496),
    ("regular/nintendo-switch", 632958, 930),
    ("regular/no-smoking-circle", 633888, 1153),
    ("regular/non-binary", 635041, 510),
    ("regular/notes", 635551, 627),
    ("regular/npm", 636178, 708),
    ("regular/npm-square", 636886, 517),
    ("regular/number-0-square", 637403, 480),
    ("regular/number-1-square", 637883, 395),
    ("regular/number-2-square", 638278, 548),
    ("regular/number-3-square", 638826, 661),
    ("regular/number-4-square", 639487, 401),
    ("regular/number-5-square", 639888, 485),
    ("regular/number-6-square", 640373, 611),
    ("regular/number-7-square", 640984, 415),
    ("regular/number-8-square", 641399, 690),
    ("regular/number-9-square", 642089, 610),
    ("regular/numbered-list-left", 642699, 1046),
    ("regular/numbered-list-right", 643745, 1036),
    ("regular/o-square", 644781, 573),
    ("regular/octagon", 645354, 736),
    ("regular/off-tag", 646090, 859),
    ("regular/oil-industry", 646949, 708),
    ("regular/okrs", 647657, 990),
    ("regular/on-tag", 648647, 562),
    ("regular/one-finger-select-hand-gesture", 649209, 1379),
    ("regular/one-point-circle", 650588, 744),
    ("regular/open-book", 651332, 776),
    ("regular/open-in-browser", 652108, 609),
    ("regular/open-in-window", 652717, 427),
    ("regular/open-new-window", 653144, 390),
    ("regular/open-select-hand-gesture", 653534, 1333),
    ("regular/open-vpn", 654867, 4301),
    ("regular/orange-half", 659168, 347),
    ("regular/orange-slice", 659515, 440),
    ("regular/orange-slice-alt", 659955, 438),
    ("regular/organic-food", 660393, 750),
    ("regular/organic-food-square", 661143, 775),
    ("regular/orthogonal-view", 661918, 781),
    ("regular/package", 662699, 441),
    ("regular/package-lock", 663140, 780),
    ("regular/packages", 663920, 1092),
    ("regular/pacman", 665012, 663),
    ("regular/page", 665675, 820),
    ("regular/page-down", 666495, 426),
    ("regular/page-edit", 666921, 1050),
    ("regular/page-flip", 667971, 733),
    ("regular/page-left", 668704, 425),
    ("regular/page-minus", 669129, 608),
    ("regular/page-minus-in", 669737, 632),
    ("regular/page-plus", 670369, 655),
    ("regular/page-plus-in", 671024, 655),
    ("regular/page-right", 671679, 426),
    ("regular/page-search", 672105, 956),
    ("regular/page-star", 673061, 1099),
    ("regular/page-up", 674160, 425),
    ("regular/palette", 674585, 1597),
    ("regular/panorama-enlarge", 676182, 710),
    ("regular/panorama-reduce", 676892, 543),
    ("regular/pants", 677435, 457),
    ("regular/pants-pockets", 677892, 775),
    ("regular/parking", 678667, 398),
    ("regular/password-check", 679065, 728),
    ("regular/password-cursor", 679793, 932),
    ("regular/password-xmark", 680725, 822),
    ("regular/paste-clipboard", 681547, 643),
    ("regular/path-arrow", 682190, 536),
    ("regular/pause", 682726, 514),
    ("regular/pause-window", 683240, 868),
    ("regular/paypal", 684108, 422),
    ("regular/pc-check", 684530, 485),
    ("regular/pc-firewall", 685015, 722),
    ("regular/pc-mouse", 685737, 315),
    ("regular/pc-no-entry", 686052, 720),
    ("regular/pc-warning", 686772, 582),
    ("regular/peace-hand", 687354, 1566),
    ("regular/peerlist", 688920, 720),
    ("regular/pen-connect-bluetooth", 689640, 625),
    ("regular/pen-connect-wifi", 690265, 844),
    ("regular/pen-tablet", 691109, 630),
    ("regular/pen-tablet-connect-usb", 691739, 1010),
    ("regular/pen-tablet-connect-wifi", 692749, 790),
    ("regular/pentagon", 693539, 534),
    ("regular/people-tag", 694073, 888),
    ("regular/percent-rotate-out", 694961, 1263),
    ("regular/percentage", 696224, 603),
    ("regular/percentage-circle", 696827, 859),
    ("regular/percentage-square", 697686, 856),
    ("regular/perspective-view", 698542, 804),
    ("regular/pharmacy-cross-circle", 699346, 826),
    ("regular/pharmacy-cross-tag", 700172, 833),
    ("regular/phone", 701005, 488),
    ("regular/phone-disabled", 701493, 612),
    ("regular/phone-income", 702105, 599),
    ("regular/phone-minus", 702704, 603),
    ("regular/phone-outcome", 703307, 599),
    ("regular/phone-paused", 703906, 674),
    ("regular/phone-plus", 704580, 667),
    ("regular/phone-xmark", 705247, 693),
    ("regular/piggy-bank", 705940, 1286),
    ("regular/pillow", 707226, 906),
    ("regular/pin", 708132, 448),
    ("regular/pin-slash", 708580, 543),
    ("regular/pine-tree", 709123, 708),
    ("regular/pinterest", 709831, 607),
    ("regular/pipe-3d", 710438, 921),
    ("regular/pizza-slice", 711359, 1018),
    ("regular/planet", 712377, 459),
    ("regular/planet-alt", 712836, 459),
    ("regular/planet-sat", 713295, 565),
    ("regular/planimetry", 713860, 1005),
    ("regular/play", 714865, 386),
    ("regular/playlist", 715251, 638),
    ("regular/playlist-play", 715889, 515),
    ("regular/playlist-plus", 716404, 523),
    ("regular/playstation-gamepad", 716927, 1008),
    ("regular/plug-type-a", 717935, 503),
    ("regular/plug-type-c", 718438, 718),
    ("regular/plug-type-g", 719156, 594),
    ("regular/plug-type-l", 719750, 712),
    ("regular/plus", 720462, 241),
    ("regular/plus-circle", 720703, 437),
    ("regular/plus-square", 721140, 462),
    ("regular/plus-square-dashed", 721602, 979),
    ("regular/png-format", 722581, 724),
    ("regular/pocket", 723305, 425),
    ("regular/podcast", 723730, 1363),
    ("regular/pokeball", 725093, 610),
    ("regular/polar-sh", 725703, 786),
    ("regular/position", 726489, 680),
    ("regular/position-align", 727169, 1905),
    ("regular/post", 729074, 698),
    ("regular/potion", 729772, 640),
    ("regular/pound", 730412, 612),
    ("regular/precision-tool", 731024, 690),
    ("regular/presentation", 731714, 817),
    ("regular/printer", 732531, 528),
    ("regular/printing-page", 733059, 856),
    ("regular/priority-down", 733915, 590),
    ("regular/priority-high", 734505, 668),
    ("regular/priority-medium", 735173, 651),
    ("regular/priority-up", 735824, 588),
    ("regular/privacy-policy", 736412, 951),
    ("regular/private-wifi", 737363, 948),
    ("regular/profile-circle", 738311, 687),
    ("regular/prohibition", 738998, 440),
    ("regular/project-curve-3d", 739438, 671),
    ("regular/puzzle", 740109, 1226),
    ("regular/qr-code", 741335, 2477),
    ("regular/question-mark", 743812, 425),
    ("regular/quote", 744237, 510),
    ("regular/quote-message", 744747, 770),
    ("regular/radiation", 745517, 1357),
    ("regular/radius", 746874, 687),
    ("regular/rain", 747561, 720),
    ("regular/raw-format", 748281, 1006),
    ("regular/receive-dollars", 749287, 599),
    ("regular/receive-euros", 749886, 650),
    ("regular/receive-pounds", 750536, 672),
    ("regular/receive-yens", 751208, 543),
    ("regular/redo", 751751, 479),
    ("regular/redo-action", 752230, 643),
    ("regular/redo-circle", 752873, 611),
    ("regular/reduce", 753484, 340),
    ("regular/refresh", 753824, 462),
    ("regular/refresh-circle", 754286, 833),
    ("regular/refresh-double", 755119, 723),
    ("regular/reload-window", 755842, 1345),
    ("regular/reminder-hand-gesture", 757187, 1561),
    ("regular/repeat", 758748, 427),
    ("regular/repeat-once", 759175, 591),
    ("regular/reply", 759766, 266),
    ("regular/reply-to-message", 760032, 551),
    ("regular/report-columns", 760583, 908),
    ("regular/reports", 761491, 421),
    ("regular/repository", 761912, 581),
    ("regular/restart", 762493, 652),
    ("regular/rewind", 763145, 654),
    ("regular/rhombus", 763799, 468),
    ("regular/rhombus-arrow-right", 764267, 737),
    ("regular/rings", 765004, 527),
    ("regular/rocket", 765531, 1001),
    ("regular/rook", 766532, 909),
    ("regular/rotate-camera-left", 767441, 1307),
    ("regular/rotate-camera-right", 768748, 1304),
    ("regular/round-flask", 770052, 929),
    ("regular/rounded-mirror", 770981, 519),
    ("regular/rss-feed", 771500, 445),
    ("regular/rss-feed-tag", 771945, 641),
    ("regular/rubik-cube", 772586, 707),
    ("regular/ruler", 773293, 388),
    ("regular/ruler-arrows", 773681, 755),
    ("regular/ruler-combine", 774436, 777),
    ("regular/ruler-minus", 775213, 479),
    ("regular/ruler-plus", 775692, 498),
    ("regular/running", 776190, 739),
    ("regular/safari", 776929, 1130),
    ("regular/safe", 778059, 1337),
    ("regular/safe-arrow-left", 779396, 1529),
    ("regular/safe-arrow-right", 780925, 1529),
    ("regular/safe-open", 782454, 1437),
    ("regular/sandals", 783891, 791),
    ("regular/scale-frame-enlarge", 784682, 1119),
    ("regular/scale-frame-reduce", 785801, 793),
    ("regular/scan-barcode", 786594, 1584),
    ("regular/scan-qr-code", 788178, 2158),
    ("regular/scanning", 790336, 976),
    ("regular/scarf", 791312, 576),
    ("regular/scissor", 791888, 628),
    ("regular/scissor-alt", 792516, 634),
    ("regular/screenshot", 793150, 1368),
    ("regular/sea-and-sun", 794518, 691),
    ("regular/sea-waves", 795209, 546),
    ("regular/search", 795755, 461),
    ("regular/search-engine", 796216, 609),
    ("regular/search-window", 796825, 957),
    ("regular/secure-window", 797782, 1019),
    ("regular/security-pass", 798801, 433),
    ("regular/select-edge-3d", 799234, 917),
    ("regular/select-face-3d", 800151, 1140),
    ("regular/select-point-3d", 801291, 790),
    ("regular/select-window", 802081, 973),
    ("regular/selective-tool", 803054, 542),
    ("regular/send", 803596, 335),
    ("regular/send-diagonal", 803931, 403),
    ("regular/send-dollars", 804334, 599),
    ("regular/send-euros", 804933, 650),
    ("regular/send-mail", 805583, 592),
    ("regular/send-pounds", 806175, 672),
    ("regular/send-yens", 806847, 543),
    ("regular/server", 807390, 719),
    ("regular/server-connection", 808109, 461),
    ("regular/settings", 808570, 790),
    ("regular/settings-profiles", 809360, 1566),
    ("regular/share-android", 810926, 856),
    ("regular/share-ios", 811782, 393),
    ("regular/shield", 812175, 472),
    ("regular/shield-alert", 812647, 672),
    ("regular/shield-alt", 813319, 773),
    ("regular/shield-broken", 814092, 581),
    ("regular/shield-check", 814673, 583),
    ("regular/shield-download", 815256, 586),
    ("regular/shield-eye", 815842, 809),
    ("regular/shield-loading", 816651, 788),
    ("regular/shield-minus", 817439, 566),
    ("regular/shield-plus-in", 818005, 589),
    ("regular/shield-question", 818594, 723),
    ("regular/shield-search", 819317, 830),
    ("regular/shield-upload", 820147, 584),
    ("regular/shield-xmark", 820731, 661),
    ("regular/shirt", 821392, 749),
    ("regular/shirt-tank-top", 822141, 640),
    ("regular/shop", 822781, 1361),
    ("regular/shop-four-tiles", 824142, 1204),
    ("regular/shop-four-tiles-window", 825346, 1044),
    ("regular/shop-window", 826390, 1201),
    ("regular/shopping-bag", 827591, 569),
    ("regular/shopping-bag-arrow-down", 828160, 679),
    ("regular/shopping-bag-arrow-up", 828839, 679),
    ("regular/shopping-bag-check", 829518, 613),
    ("regular/shopping-bag-minus", 830131, 671),
    ("regular/shopping-bag-plus", 830802, 718),
    ("regular/shopping-bag-pocket", 831520, 757),
    ("regular/shopping-bag-warning", 832277, 719),
    ("regular/shopping-code", 832996, 1226),
    ("regular/shopping-code-check", 834222, 1139),
    ("regular/shopping-code-xmark", 835361, 1245),
    ("regular/short-pants", 836606, 458),
    ("regular/short-pants-pockets", 837064, 785),
    ("regular/shortcut-square", 837849, 588),
    ("regular/shuffle", 838437, 687),
    ("regular/sidebar-collapse", 839124, 539),
    ("regular/sidebar-expand", 839663, 538),
    ("regular/sigma-function", 840201, 418),
    ("regular/simple-cart", 840619, 539),
    ("regular/sine-wave", 841158, 685),
    ("regular/single-tap-gesture", 841843, 501),
    ("regular/skateboard", 842344, 653),
    ("regular/skateboarding", 842997, 1070),
    ("regular/skip-next", 844067, 479),
    ("regular/skip-prev", 844546, 481),
    ("regular/slash", 845027, 217),
    ("regular/slash-square", 845244, 439),
    ("regular/sleeper-chair", 845683, 759),
    ("regular/slips", 846442, 596),
    ("regular/small-lamp", 847038, 775),
    ("regular/small-lamp-alt", 847813, 629),
    ("regular/smartphone-device", 848442, 423),
    ("regular/smoking", 848865, 751),
    ("regular/snapchat", 849616, 718),
    ("regular/snow", 850334, 522),
    ("regular/snow-flake", 850856, 504),
    ("regular/soap", 851360, 462),
    ("regular/soccer-ball", 851822, 751),
    ("regular/sofa", 852573, 666),
    ("regular/soil", 853239, 1684),
    ("regular/soil-alt", 854923, 1470),
    ("regular/sort", 856393, 620),
    ("regular/sort-down", 857013, 607),
    ("regular/sort-up", 857620, 600),
    ("regular/sound-high", 858220, 749),
    ("regular/sound-low", 858969, 609),
    ("regular/sound-min", 859578, 561),
    ("regular/sound-off", 860139, 620),
    ("regular/spades", 860759, 525),
    ("regular/spark", 861284, 300),
    ("regular/sparks", 861584, 487),
    ("regular/sphere", 862071, 460),
    ("regular/spiral", 862531, 1290),
    ("regular/split-area", 863821, 591),
    ("regular/split-square-dashed", 864412, 770),
    ("regular/spock-hand-gesture", 865182, 1212),
    ("regular/spotify", 866394, 664),
    ("regular/square", 867058, 345),
    ("regular/square-3d-corner-to-corner", 867403, 724),
    ("regular/square-3d-from-center", 868127, 520),
    ("regular/square-3d-three-points", 868647, 1319),
    ("regular/square-cursor", 869966, 522),
    ("regular/square-dashed", 870488, 862),
    ("regular/square-wave", 871350, 434),
    ("regular/stackoverflow", 871784, 761),
    ("regular/star", 872545, 617),
    ("regular/star-dashed", 873162, 1634),
    ("regular/star-half-dashed", 874796, 1313),
    ("regular/stat-down", 876109, 343),
    ("regular/stat-up", 876452, 343),
    ("regular/stats-down-square", 876795, 599),
    ("regular/stats-report", 877394, 811),
    ("regular/stats-up-square", 878205, 599),
    ("regular/strategy", 878804, 737),
    ("regular/stretching", 879541, 589),
    ("regular/strikethrough", 880130, 479),
    ("regular/stroller", 880609, 1005),
    ("regular/style-border", 881614, 645),
    ("regular/submit-document", 882259, 620),
    ("regular/substract", 882879, 1049),
    ("regular/suggestion", 883928, 654),
    ("regular/suitcase", 884582, 376),
    ("regular/sun-light", 884958, 1062),
    ("regular/svg-format", 886020, 825),
    ("regular/sweep-3d", 886845, 725),
    ("regular/swimming", 887570, 975),
    ("regular/swipe-down-gesture", 888545, 350),
    ("regular/swipe-left-gesture", 888895, 350),
    ("regular/swipe-right-gesture", 889245, 350),
    ("regular/swipe-two-fingers-down-gesture", 889595, 589),
    ("regular/swipe-two-fingers-left-gesture", 890184, 593),
    ("regular/swipe-two-fingers-right-gesture", 890777, 589),
    ("regular/swipe-two-fingers-up-gesture", 891366, 593),
    ("regular/swipe-up-gesture", 891959, 350),
    ("regular/switch-off", 892309, 509),
    ("regular/switch-on", 892818, 518),
    ("regular/system-restart", 893336, 946),
    ("regular/system-shut", 894282, 411),
    ("regular/table", 894693, 775),
    ("regular/table-2-columns", 895468, 572),
    ("regular/table-rows", 896040, 459),
    ("regular/task-list", 896499, 785),
    ("regular/telegram", 897284, 284),
    ("regular/telegram-circle", 897568, 454),
    ("regular/temperature-down", 898022, 1064),
    ("regular/temperature-high", 899086, 1134),
    ("regular/temperature-low", 900220, 1135),
    ("regular/temperature-up", 901355, 1057),
    ("regular/tennis-ball", 902412, 613),
    ("regular/tennis-ball-alt", 903025, 698),
    ("regular/terminal", 903723, 314),
    ("regular/terminal-tag", 904037, 517),
    ("regular/test-tube", 904554, 525),
    ("regular/text", 905079, 332),
    ("regular/text-arrows-up-down", 905411, 473),
    ("regular/text-box", 905884, 611),
    ("regular/text-magnifying-glass", 906495, 675),
    ("regular/text-size", 907170, 548),
    ("regular/text-square", 907718, 550),
    ("regular/threads", 908268, 488),
    ("regular/three-points-circle", 908756, 1331),
    ("regular/three-stars", 910087, 1592),
    ("regular/thumbs-down", 911679, 697),
    ("regular/thumbs-up", 912376, 671),
    ("regular/thunderstorm", 913047, 460),
    ("regular/tif-format", 913507, 780),
    ("regular/tiff-format", 914287, 970),
    ("regular/tiktok", 915257, 521),
    ("regular/time-zone", 915778, 1084),
    ("regular/timer", 916862, 507),
    ("regular/timer-off", 917369, 708),
    ("regular/tools", 918077, 1151),
    ("regular/tournament", 919228, 544),
    ("regular/tower", 919772, 769),
    ("regular/tower-check", 920541, 870),
    ("regular/tower-no-access", 921411, 1052),
    ("regular/tower-warning", 922463, 970),
    ("regular/trademark", 923433, 580),
    ("regular/train", 924013, 1071),
    ("regular/tram", 925084, 1102),
    ("regular/transition-down", 926186, 567),
    ("regular/transition-left", 926753, 559),
    ("regular/transition-right", 927312, 563),
    ("regular/transition-up", 927875, 563),
    ("regular/translate", 928438, 557),
    ("regular/trash", 928995, 531),
    ("regular/treadmill", 929526, 1079),
    ("regular/tree", 930605, 692),
    ("regular/trekking", 931297, 767),
    ("regular/trello", 932064, 780),
    ("regular/triangle", 932844, 399),
    ("regular/triangle-flag", 933243, 340),
    ("regular/triangle-flag-circle", 933583, 459),
    ("regular/triangle-flag-two-stripes", 934042, 446),
    ("regular/trophy", 934488, 1085),
    ("regular/truck", 935573, 1093),
    ("regular/truck-green", 936666, 1207),
    ("regular/truck-length", 937873, 1257),
    ("regular/tunnel", 939130, 662),
    ("regular/tv", 939792, 404),
    ("regular/tv-fix", 940196, 903),
    ("regular/tv-warning", 941099, 602),
    ("regular/twitter", 941701, 730),
    ("regular/two-points-circle", 942431, 1245),
    ("regular/two-seater-sofa", 943676, 817),
    ("regular/type", 944493, 664),
    ("regular/u-turn-arrow-left", 945157, 440),
    ("regular/u-turn-arrow-right", 945597, 445),
    ("regular/umbrella", 946042, 943),
    ("regular/underline", 946985, 368),
    ("regular/underline-square", 947353, 561),
    ("regular/undo", 947914, 484),
    ("regular/undo-action", 948398, 641),
    ("regular/undo-circle", 949039, 619),
    ("regular/union", 949658, 500),
    ("regular/union-alt", 950158, 499),
    ("regular/union-horiz-alt", 950657, 503),
    ("regular/unity", 951160, 338),
    ("regular/unity-5", 951498, 815),
    ("regular/unjoin-3d", 952313, 545),
    ("regular/upload", 952858, 336),
    ("regular/upload-data-window", 953194, 804),
    ("regular/upload-square", 953998, 529),
    ("regular/usb", 954527, 1036),
    ("regular/user", 955563, 467),
    ("regular/user-badge-check", 956030, 1516),
    ("regular/user-bag", 957546, 864),
    ("regular/user-cart", 958410, 826),
    ("regular/user-circle", 959236, 521),
    ("regular/user-crown", 959757, 610),
    ("regular/user-love", 960367, 943),
    ("regular/user-plus", 961310, 581),
    ("regular/user-scan", 961891, 842),
    ("regular/user-square", 962733, 667),
    ("regular/user-star", 963400, 966),
    ("regular/user-xmark", 964366, 652),
    ("regular/vegan", 965018, 607),
    ("regular/vegan-circle", 965625, 779),
    ("regular/vegan-square", 966404, 805),
    ("regular/vehicle-green", 967209, 1271),
    ("regular/vertical-merge", 968480, 555),
    ("regular/vertical-split", 969035, 553),
    ("regular/vials", 969588, 699),
    ("regular/video-camera", 970287, 464),
    ("regular/video-camera-off", 970751, 556),
    ("regular/video-projector", 971307, 1310),
    ("regular/view-360", 972617, 1009),
    ("regular/view-columns-2", 973626, 334),
    ("regular/view-columns-3", 973960, 354),
    ("regular/view-grid", 974314, 908),
    ("regular/view-structure-down", 975222, 706),
    ("regular/view-structure-up", 975928, 714),
    ("regular/voice", 976642, 592),
    ("regular/voice-check", 977234, 703),
    ("regular/voice-circle", 977937, 788),
    ("regular/voice-lock-circle", 978725, 1207),
    ("regular/voice-scan", 979932, 964),
    ("regular/voice-square", 980896, 813),
    ("regular/voice-xmark", 981709, 797),
    ("regular/vr-tag", 982506, 651),
    ("regular/vue-js", 983157, 364),
    ("regular/waist", 983521, 908),
    ("regular/walking", 984429, 773),
    ("regular/wallet", 985202, 662),
    ("regular/warning-circle", 985864, 520),
    ("regular/warning-hexagon", 986384, 770),
    ("regular/warning-square", 987154, 514),
    ("regular/warning-triangle", 987668, 536),
    ("regular/warning-window", 988204, 879),
    ("regular/wash", 989083, 497),
    ("regular/washing-machine", 989580, 786),
    ("regular/watering-soil", 990366, 1240),
    ("regular/web-window", 991606, 437),
    ("regular/web-window-energy-consumption", 992043, 550),
    ("regular/web-window-xmark", 992593, 568),
    ("regular/webp-format", 993161, 1181),
    ("regular/weight", 994342, 868),
    ("regular/weight-alt", 995210, 962),
    ("regular/whatsapp", 996172, 726),
    ("regular/white-flag", 996898, 382),
    ("regular/wifi", 997280, 572),
    ("regular/wifi-off", 997852, 817),
    ("regular/wifi-signal-none", 998669, 496),
    ("regular/wifi-tag", 999165, 651),
    ("regular/wifi-warning", 999816, 693),
    ("regular/wifi-xmark", 1000509, 784),
    ("regular/wind", 1001293, 593),
    ("regular/window-check", 1001886, 779),
    ("regular/window-lock", 1002665, 1049),
    ("regular/window-no-access", 1003714, 1023),
    ("regular/window-tabs", 1004737, 461),
    ("regular/window-xmark", 1005198, 869),
    ("regular/windows", 1006067, 474),
    ("regular/wolf", 1006541, 1122),
    ("regular/wrap-text", 1007663, 580),
    ("regular/wrench", 1008243, 708),
    ("regular/wristwatch", 1008951, 734),
    ("regular/www", 1009685, 1356),
    ("regular/x", 1011041, 471),
    ("regular/x-square", 1011512, 533),
    ("regular/xbox-a", 1012045, 517),
    ("regular/xbox-b", 1012562, 630),
    ("regular/xbox-x", 1013192, 509),
    ("regular/xbox-y", 1013701, 513),
    ("regular/xmark", 1014214, 315),
    ("regular/xmark-circle", 1014529, 509),
    ("regular/xmark-square", 1015038, 516),
    ("regular/xray-view", 1015554, 1010),
    ("regular/y-square", 1016564, 536),
    ("regular/yelp", 1017100, 1225),
    ("regular/yen", 1018325, 419),
    ("regular/yen-square", 1018744, 618),
    ("regular/yoga", 1019362, 1019),
    ("regular/youtube", 1020381, 829),
    ("regular/z-square", 1021210, 445),
    ("regular/zoom-in", 1021655, 578),
    ("regular/zoom-out", 1022233, 555),
    ("solid/adobe-after-effects", 1022788, 1155),
    ("solid/adobe-illustrator", 1023943, 1125),
    ("solid/adobe-indesign", 1025068, 827),
    ("solid/adobe-lightroom", 1025895, 1035),
    ("solid/adobe-photoshop", 1026930, 1459),
    ("solid/adobe-xd", 1028389, 1172),
    ("solid/airplay", 1029561, 499),
    ("solid/alarm", 1030060, 1148),
    ("solid/align-bottom-box", 1031208, 1127),
    ("solid/align-horizontal-centers", 1032335, 418),
    ("solid/align-horizontal-spacing", 1032753, 524),
    ("solid/align-left-box", 1033277, 1231),
    ("solid/align-right-box", 1034508, 1214),
    ("solid/align-top-box", 1035722, 1126),
    ("solid/align-vertical-centers", 1036848, 415),
    ("solid/align-vertical-spacing", 1037263, 526),
    ("solid/app-notification", 1037789, 653),
    ("solid/app-store", 1038442, 1146),
    ("solid/apple-shortcuts", 1039588, 1207),
    ("solid/arrow-down-circle", 1040795, 729),
    ("solid/arrow-down-left-circle", 1041524, 746),
    ("solid/arrow-down-left-square", 1042270, 882),
    ("solid/arrow-down-right-circle", 1043152, 882),
    ("solid/arrow-down-right-square", 1044034, 907),
    ("solid/arrow-left-circle", 1044941, 734),
    ("solid/arrow-left-tag", 1045675, 764),
    ("solid/arrow-right-circle", 1046439, 729),
    ("solid/arrow-right-tag", 1047168, 752),
    ("solid/arrow-up-circle", 1047920, 734),
    ("solid/arrow-up-left-circle", 1048654, 839),
    ("solid/arrow-up-left-square", 1049493, 864),
    ("solid/arrow-up-right-circle", 1050357, 839),
    ("solid/arrow-up-right-square", 1051196, 864),
    ("solid/bathroom", 1052060, 977),
    ("solid/bell-notification", 1053037, 2049),
    ("solid/bitcoin-circle", 1055086, 1918),
    ("solid/bluetooth-tag", 1057004, 1167),
    ("solid/bold-square", 1058171, 2249),
    ("solid/book", 1060420, 736),
    ("solid/bookmark", 1061156, 360),
    ("solid/bookmark-circle", 1061516, 672),
    ("solid/bubble-search", 1062188, 1637),
    ("solid/bubble-xmark", 1063825, 1408),
    ("solid/bug", 1065233, 1764),
    ("solid/cable-tag", 1066997, 799),
    ("solid/calendar-arrow-down", 1067796, 1893),
    ("solid/calendar-arrow-up", 1069689, 1876),
    ("solid/calendar-check", 1071565, 1753),
    ("solid/calendar-minus", 1073318, 1636),
    ("solid/calendar-plus", 1074954, 1951),
    ("solid/calendar-rotate", 1076905, 2883),
    ("solid/calendar-xmark", 1079788, 2012),
    ("solid/camera", 1081800, 693),
    ("solid/cash", 1082493, 978),
    ("solid/center-align", 1083471, 2222),
    ("solid/chat-bubble", 1085693, 968),
    ("solid/chat-bubble-check", 1086661, 819),
    ("solid/chat-bubble-empty", 1087480, 503),
    ("solid/chat-bubble-question", 1087983, 1698),
    ("solid/chat-bubble-translate", 1089681, 1483),
    ("solid/chat-bubble-warning", 1091164, 893),
    ("solid/chat-bubble-xmark", 1092057, 1022),
    ("solid/chat-lines", 1093079, 828),
    ("solid/chat-minus-in", 1093907, 667),
    ("solid/chat-plus-in", 1094574, 834),
    ("solid/check-circle", 1095408, 651),
    ("solid/check-square", 1096059, 671),
    ("solid/clock", 1096730, 546),
    ("solid/closed-captions-tag", 1097276, 1634),
    ("solid/cloud-square", 1098910, 898),
    ("solid/comp-align-bottom", 1099808, 415),
    ("solid/comp-align-left", 1100223, 414),
    ("solid/comp-align-right", 1100637, 415),
    ("solid/comp-align-top", 1101052, 413),
    ("solid/compass", 1101465, 712),
    ("solid/component", 1102177, 1483),
    ("solid/cooling-square", 1103660, 1046),
    ("solid/credit-card", 1104706, 435),
    ("solid/cube-dots", 1105141, 2185),
    ("solid/cube-scan", 1107326, 2164),
    ("solid/database", 1109490, 3284),
    ("solid/database-check", 1112774, 3492),
    ("solid/database-tag", 1116266, 1810),
    ("solid/database-xmark", 1118076, 3179),
    ("solid/design-nib", 1121255, 1490),
    ("solid/diameter", 1122745, 986),
    ("solid/divide", 1123731, 1445),
    ("solid/divide-three", 1125176, 2048),
    ("solid/dogecoin-circle", 1127224, 1255),
    ("solid/dollar-circle", 1128479, 1846),
    ("solid/dots-grid-3x3", 1130325, 2332),
    ("solid/download-circle", 1132657, 893),
    ("solid/download-square", 1133550, 924),
    ("solid/drag", 1134474, 1912),
    ("solid/droplet", 1136386, 283),
    ("solid/droplet-snow-flake-in", 1136669, 1770),
    ("solid/erase", 1138439, 747),
    ("solid/ethereum-circle", 1139186, 900),
    ("solid/euro-square", 1140086, 1416),
    ("solid/eye", 1141502, 469),
    ("solid/facetime", 1141971, 640),
    ("solid/fast-arrow-down-square", 1142611, 1008),
    ("solid/fast-arrow-left-square", 1143619, 1006),
    ("solid/fast-arrow-right-square", 1144625, 1012),
    ("solid/fast-arrow-up-square", 1145637, 1007),
    ("solid/fill-color", 1146644, 908),
    ("solid/filter", 1147552, 699),
    ("solid/filter-list-circle", 1148251, 845),
    ("solid/flash", 1149096, 637),
    ("solid/flask", 1149733, 1648),
    ("solid/forward", 1151381, 712),
    ("solid/frame-tool", 1152093, 527),
    ("solid/fx-tag", 1152620, 1164),
    ("solid/git", 1153784, 1927),
    ("solid/google-circle", 1155711, 831),
    ("solid/graduation-cap", 1156542, 1192),
    ("solid/hd-display", 1157734, 1376),
    ("solid/headset", 1159110, 974),
    ("solid/headset-bolt", 1160084, 1101),
    ("solid/headset-warning", 1161185, 1213),
    ("solid/heart", 1162398, 638),
    ("solid/heating-square", 1163036, 2116),
    ("solid/help-circle", 1165152, 1578),
    ("solid/help-square", 1166730, 1588),
    ("solid/horiz-distribution-left", 1168318, 718),
    ("solid/horiz-distribution-right", 1169036, 728),
    ("solid/hospital-circle", 1169764, 7053),
    ("solid/ice-cream", 1176817, 847),
    ("solid/info-circle", 1177664, 742),
    ("solid/italic-square", 1178406, 723),
    ("solid/keyframe", 1179129, 428),
    ("solid/keyframe-align-center", 1179557, 1353),
    ("solid/keyframe-align-horizontal", 1180910, 889),
    ("solid/keyframe-align-vertical", 1181799, 889),
    ("solid/keyframe-minus", 1182688, 660),
    ("solid/keyframe-minus-in", 1183348, 661),
    ("solid/keyframe-plus", 1184009, 826),
    ("solid/keyframe-plus-in", 1184835, 822),
    ("solid/keyframe-position", 1185657, 746),
    ("solid/keyframes", 1186403, 783),
    ("solid/keyframes-couple", 1187186, 979),
    ("solid/label", 1188165, 418),
    ("solid/litecoin-circle", 1188583, 807),
    ("solid/long-arrow-down-left", 1189390, 767),
    ("solid/long-arrow-down-right", 1190157, 780),
    ("solid/long-arrow-left-down", 1190937, 786),
    ("solid/long-arrow-left-up", 1191723, 789),
    ("solid/long-arrow-right-down", 1192512, 793),
    ("solid/long-arrow-right-up", 1193305, 796),
    ("solid/long-arrow-up-left", 1194101, 767),
    ("solid/long-arrow-up-right", 1194868, 780),
    ("solid/magnet", 1195648, 1467),
    ("solid/mail", 1197115, 647),
    ("solid/mail-in", 1197762, 1394),
    ("solid/mail-open", 1199156, 772),
    ("solid/mail-out", 1199928, 1115),
    ("solid/medal", 1201043, 1101),
    ("solid/medal-1st", 1202144, 1416),
    ("solid/message", 1203560, 411),
    ("solid/message-alert", 1203971, 796),
    ("solid/message-text", 1204767, 718),
    ("solid/microphone", 1205485, 515),
    ("solid/microphone-check", 1206000, 643),
    ("solid/microphone-minus", 1206643, 640),
    ("solid/microphone-mute", 1207283, 1550),
    ("solid/microphone-plus", 1208833, 679),
    ("solid/microphone-speaking", 1209512, 643),
    ("solid/microphone-warning", 1210155, 754),
    ("solid/microscope", 1210909, 1796),
    ("solid/minus-circle", 1212705, 488),
    ("solid/minus-square", 1213193, 519),
    ("solid/money-square", 1213712, 1875),
    ("solid/multi-bubble", 1215587, 1506),
    ("solid/music-note", 1217093, 484),
    ("solid/music-note-plus", 1217577, 609),
    ("solid/nav-arrow-down", 1218186, 479),
    ("solid/nav-arrow-left", 1218665, 480),
    ("solid/nav-arrow-right", 1219145, 480),
    ("solid/nav-arrow-up", 1219625, 479),
    ("solid/network", 1220104, 654),
    ("solid/network-left", 1220758, 746),
    ("solid/network-reverse", 1221504, 719),
    ("solid/network-right", 1222223, 724),
    ("solid/number-0-square", 1222947, 703),
    ("solid/number-1-square", 1223650, 660),
    ("solid/number-2-square", 1224310, 1239),
    ("solid/number-3-square", 1225549, 1220),
    ("solid/number-4-square", 1226769, 778),
    ("solid/number-5-square", 1227547, 1005),
    ("solid/number-6-square", 1228552, 1457),
    ("solid/number-7-square", 1230009, 954),
    ("solid/number-8-square", 1230963, 1542),
    ("solid/number-9-square", 1232505, 1449),
    ("solid/page-down", 1233954, 665),
    ("solid/page-left", 1234619, 665),
    ("solid/page-right", 1235284, 665),
    ("solid/page-up", 1235949, 665),
    ("solid/path-arrow", 1236614, 1119),
    ("solid/pause", 1237733, 535),
    ("solid/peerlist", 1238268, 946),
    ("solid/percentage-circle", 1239214, 889),
    ("solid/percentage-square", 1240103, 914),
    ("solid/phone", 1241017, 721),
    ("solid/phone-income", 1241738, 1194),
    ("solid/phone-minus", 1242932, 1016),
    ("solid/phone-outcome", 1243948, 1194),
    ("solid/phone-paused", 1245142, 1199),
    ("solid/phone-plus", 1246341, 1256),
    ("solid/phone-xmark", 1247597, 1467),
    ("solid/pin", 1249064, 487),
    ("solid/pin-slash", 1249551, 768),
    ("solid/planet", 1250319, 1833),
    ("solid/play", 1252152, 406),
    ("solid/plus-circle", 1252558, 661),
    ("solid/plus-square", 1253219, 686),
    ("solid/pocket", 1253905, 672),
    ("solid/podcast", 1254577, 1353),
    ("solid/post", 1255930, 1159),
    ("solid/presentation", 1257089, 1447),
    ("solid/priority-down", 1258536, 1055),
    ("solid/priority-high", 1259591, 1013),
    ("solid/priority-medium", 1260604, 936),
    ("solid/priority-up", 1261540, 1061),
    ("solid/quote", 1262601, 1086),
    ("solid/quote-message", 1263687, 1264),
    ("solid/radiation", 1264951, 3056),
    ("solid/radius", 1268007, 842),
    ("solid/redo-circle", 1268849, 10297),
    ("solid/refresh-circle", 1279146, 1419),
    ("solid/reports", 1280565, 318),
    ("solid/rewind", 1280883, 713),
    ("solid/rhombus-arrow-right", 1281596, 1187),
    ("solid/round-flask", 1282783, 1734),
    ("solid/rss-feed-tag", 1284517, 1244),
    ("solid/send", 1285761, 613),
    ("solid/send-diagonal", 1286374, 819),
    ("solid/send-mail", 1287193, 1292),
    ("solid/server", 1288485, 1088),
    ("solid/server-connection", 1289573, 989),
    ("solid/share-android", 1290562, 954),
    ("solid/shortcut-square", 1291516, 1360),
    ("solid/skip-next", 1292876, 518),
    ("solid/skip-prev", 1293394, 520),
    ("solid/snapchat", 1293914, 2518),
    ("solid/sound-high", 1296432, 3743),
    ("solid/sound-low", 1300175, 2018),
    ("solid/sound-min", 1302193, 784),
    ("solid/sound-off", 1302977, 1273),
    ("solid/spark", 1304250, 320),
    ("solid/sparks", 1304570, 546),
    ("solid/square-cursor", 1305116, 561),
    ("solid/star", 1305677, 637),
    ("solid/stats-down-square", 1306314, 832),
    ("solid/stats-up-square", 1307146, 832),
    ("solid/style-border", 1307978, 646),
    ("solid/test-tube", 1308624, 1573),
    ("solid/text-square", 1310197, 813),
    ("solid/three-stars", 1311010, 1690),
    ("solid/tiktok", 1312700, 1037),
    ("solid/timer", 1313737, 736),
    ("solid/transition-down", 1314473, 1209),
    ("solid/transition-left", 1315682, 1207),
    ("solid/transition-right", 1316889, 1217),
    ("solid/transition-up", 1318106, 1207),
    ("solid/trash", 1319313, 694),
    ("solid/underline-square", 1320007, 824),
    ("solid/undo-circle", 1320831, 1954),
    ("solid/upload-square", 1322785, 929),
    ("solid/usb", 1323714, 1210),
    ("solid/vials", 1324924, 884),
    ("solid/wallet", 1325808, 631),
    ("solid/warning-circle", 1326439, 729),
    ("solid/warning-square", 1327168, 754),
    ("solid/warning-triangle", 1327922, 775),
    ("solid/web-window", 1328697, 549),
    ("solid/web-window-energy-consumption", 1329246, 1015),
    ("solid/web-window-xmark", 1330261, 1058),
    ("solid/whatsapp", 1331319, 1040),
    ("solid/white-flag", 1332359, 590),
    ("solid/wifi-signal-none", 1332949, 551),
    ("solid/wifi-tag", 1333500, 1132),
    ("solid/wifi-warning", 1334632, 950),
    ("solid/window-tabs", 1335582, 686),
    ("solid/wolf", 1336268, 2491),
    ("solid/xmark-circle", 1338759, 845),
    ("solid/xmark-square", 1339604, 855),
    ("solid/yen-square", 1340459, 1051),
    ("solid/youtube", 1341510, 1553),
];

/// Distinct icon names (sorted; metadata only).
pub const NAMES: &[&str] = &[
    "accessibility",
    "accessibility-sign",
    "accessibility-tech",
    "activity",
    "adobe-after-effects",
    "adobe-illustrator",
    "adobe-indesign",
    "adobe-lightroom",
    "adobe-photoshop",
    "adobe-xd",
    "african-tree",
    "agile",
    "air-conditioner",
    "airplane",
    "airplane-helix",
    "airplane-helix-45deg",
    "airplane-off",
    "airplane-rotation",
    "airplay",
    "alarm",
    "album",
    "album-carousel",
    "album-list",
    "album-open",
    "align-bottom-box",
    "align-center",
    "align-horizontal-centers",
    "align-horizontal-spacing",
    "align-justify",
    "align-left",
    "align-left-box",
    "align-right",
    "align-right-box",
    "align-top-box",
    "align-vertical-centers",
    "align-vertical-spacing",
    "angle-tool",
    "antenna",
    "antenna-off",
    "antenna-signal",
    "antenna-signal-tag",
    "app-notification",
    "app-store",
    "app-window",
    "apple",
    "apple-half",
    "apple-imac-2021",
    "apple-imac-2021-side",
    "apple-mac",
    "apple-shortcuts",
    "apple-swift",
    "apple-wallet",
    "ar-tag",
    "arc-3d",
    "arc-3d-center-point",
    "arcade",
    "archery",
    "archery-match",
    "archive",
    "area-search",
    "arrow-archery",
    "arrow-down",
    "arrow-down-circle",
    "arrow-down-left",
    "arrow-down-left-circle",
    "arrow-down-left-square",
    "arrow-down-right",
    "arrow-down-right-circle",
    "arrow-down-right-square",
    "arrow-down-tag",
    "arrow-email-forward",
    "arrow-enlarge-tag",
    "arrow-left",
    "arrow-left-circle",
    "arrow-left-tag",
    "arrow-reduce-tag",
    "arrow-right",
    "arrow-right-circle",
    "arrow-right-tag",
    "arrow-separate",
    "arrow-separate-vertical",
    "arrow-union",
    "arrow-union-vertical",
    "arrow-up",
    "arrow-up-circle",
    "arrow-up-left",
    "arrow-up-left-circle",
    "arrow-up-left-square",
    "arrow-up-right",
    "arrow-up-right-circle",
    "arrow-up-right-square",
    "arrow-up-tag",
    "arrows-up-from-line",
    "asana",
    "asterisk",
    "at-sign",
    "at-sign-circle",
    "atom",
    "attachment",
    "augmented-reality",
    "auto-flash",
    "avi-format",
    "axes",
    "backward-15-seconds",
    "badge-check",
    "bag",
    "balcony",
    "bank",
    "barcode",
    "basketball",
    "basketball-field",
    "bathroom",
    "battery-25",
    "battery-50",
    "battery-75",
    "battery-charging",
    "battery-empty",
    "battery-full",
    "battery-indicator",
    "battery-slash",
    "battery-warning",
    "bbq",
    "beach-bag",
    "bed",
    "bed-ready",
    "behance",
    "behance-tag",
    "bell",
    "bell-notification",
    "bell-off",
    "bicycle",
    "bin",
    "bin-full",
    "bin-half",
    "bin-minus-in",
    "bin-plus-in",
    "binocular",
    "birthday-cake",
    "bishop",
    "bitbucket",
    "bitcoin-circle",
    "bitcoin-rotate-out",
    "bluetooth",
    "bluetooth-tag",
    "bold",
    "bold-square",
    "bonfire",
    "book",
    "book-lock",
    "book-stack",
    "bookmark",
    "bookmark-book",
    "bookmark-circle",
    "border-bl",
    "border-bottom",
    "border-br",
    "border-inner",
    "border-left",
    "border-out",
    "border-right",
    "border-tl",
    "border-top",
    "border-tr",
    "bounce-left",
    "bounce-right",
    "bowling-ball",
    "box",
    "box-3d-center",
    "box-3d-point",
    "box-3d-three-points",
    "box-iso",
    "boxing-glove",
    "brain",
    "brain-electricity",
    "brain-research",
    "brain-warning",
    "bread-slice",
    "bridge-3d",
    "bridge-surface",
    "bright-crown",
    "bright-star",
    "brightness",
    "brightness-window",
    "bubble-download",
    "bubble-income",
    "bubble-outcome",
    "bubble-search",
    "bubble-star",
    "bubble-upload",
    "bubble-warning",
    "bubble-xmark",
    "bug",
    "building",
    "bus",
    "bus-green",
    "bus-stop",
    "c-square",
    "cable-tag",
    "calculator",
    "calendar",
    "calendar-arrow-down",
    "calendar-arrow-up",
    "calendar-check",
    "calendar-minus",
    "calendar-plus",
    "calendar-rotate",
    "calendar-xmark",
    "camera",
    "candlestick-chart",
    "car",
    "card-lock",
    "card-no-access",
    "card-reader",
    "card-shield",
    "card-wallet",
    "cart",
    "cart-alt",
    "cart-minus",
    "cart-plus",
    "cash",
    "cell-2x2",
    "cellar",
    "center-align",
    "chat-bubble",
    "chat-bubble-check",
    "chat-bubble-empty",
    "chat-bubble-question",
    "chat-bubble-translate",
    "chat-bubble-warning",
    "chat-bubble-xmark",
    "chat-lines",
    "chat-minus-in",
    "chat-plus-in",
    "check",
    "check-circle",
    "check-square",
    "chocolate",
    "chromecast",
    "chromecast-active",
    "church",
    "church-side",
    "cigarette-slash",
    "cinema-old",
    "circle",
    "circle-spark",
    "city",
    "clipboard-check",
    "clock",
    "clock-rotate-right",
    "closed-captions-tag",
    "closet",
    "cloud",
    "cloud-bookmark",
    "cloud-check",
    "cloud-desync",
    "cloud-download",
    "cloud-square",
    "cloud-sunny",
    "cloud-sync",
    "cloud-upload",
    "cloud-xmark",
    "code",
    "code-brackets",
    "code-brackets-square",
    "codepen",
    "coffee-cup",
    "coin-slash",
    "coins",
    "coins-swap",
    "collage-frame",
    "collapse",
    "color-filter",
    "color-picker",
    "color-wheel",
    "combine",
    "commodity",
    "community",
    "comp-align-bottom",
    "comp-align-left",
    "comp-align-right",
    "comp-align-top",
    "compact-disc",
    "compass",
    "component",
    "compress",
    "compress-lines",
    "computer",
    "constrained-surface",
    "consumable",
    "contactless",
    "control-slider",
    "cookie",
    "cooling-square",
    "copy",
    "copyright",
    "corner-bottom-left",
    "corner-bottom-right",
    "corner-top-left",
    "corner-top-right",
    "cpu",
    "cpu-warning",
    "cracked-egg",
    "creative-commons",
    "credit-card",
    "credit-card-slash",
    "credit-cards",
    "crib",
    "crop",
    "crop-rotate-bl",
    "crop-rotate-br",
    "crop-rotate-tl",
    "crop-rotate-tr",
    "crown",
    "crown-circle",
    "css3",
    "cube",
    "cube-bandage",
    "cube-cut-with-curve",
    "cube-dots",
    "cube-hole",
    "cube-replace-face",
    "cube-scan",
    "cursor-pointer",
    "curve-array",
    "cut",
    "cutlery",
    "cycling",
    "cylinder",
    "dash-flag",
    "dashboard",
    "dashboard-dots",
    "dashboard-speed",
    "data-transfer-both",
    "data-transfer-check",
    "data-transfer-down",
    "data-transfer-up",
    "data-transfer-warning",
    "database",
    "database-backup",
    "database-check",
    "database-export",
    "database-monitor",
    "database-restore",
    "database-script",
    "database-script-minus",
    "database-script-plus",
    "database-search",
    "database-settings",
    "database-star",
    "database-stats",
    "database-tag",
    "database-warning",
    "database-xmark",
    "de-compress",
    "delivery",
    "delivery-truck",
    "depth",
    "design-nib",
    "design-pencil",
    "desk",
    "developer",
    "dew-point",
    "dialpad",
    "diameter",
    "dice-five",
    "dice-four",
    "dice-one",
    "dice-six",
    "dice-three",
    "dice-two",
    "dimmer-switch",
    "director-chair",
    "discord",
    "dishwasher",
    "display-4k",
    "divide",
    "divide-three",
    "dna",
    "dns",
    "doc-magnifying-glass",
    "doc-magnifying-glass-in",
    "doc-star",
    "doc-star-in",
    "dogecoin-circle",
    "dogecoin-rotate-out",
    "dollar",
    "dollar-circle",
    "domotic-warning",
    "donate",
    "dot-arrow-down",
    "dot-arrow-left",
    "dot-arrow-right",
    "dot-arrow-up",
    "dots-grid-3x3",
    "double-check",
    "download",
    "download-circle",
    "download-data-window",
    "download-square",
    "drag",
    "drag-hand-gesture",
    "drawer",
    "dribbble",
    "drone",
    "drone-charge-full",
    "drone-charge-half",
    "drone-charge-low",
    "drone-check",
    "drone-landing",
    "drone-refresh",
    "drone-take-off",
    "drone-xmark",
    "droplet",
    "droplet-check",
    "droplet-half",
    "droplet-snow-flake-in",
    "ease-curve-control-points",
    "ease-in",
    "ease-in-control-point",
    "ease-in-out",
    "ease-out",
    "ease-out-control-point",
    "ecology-book",
    "edit",
    "edit-pencil",
    "egg",
    "eject",
    "electronics-chip",
    "electronics-transistor",
    "elevator",
    "ellipse-3d",
    "ellipse-3d-three-points",
    "emoji",
    "emoji-ball",
    "emoji-blink-left",
    "emoji-blink-right",
    "emoji-look-down",
    "emoji-look-left",
    "emoji-look-right",
    "emoji-look-up",
    "emoji-puzzled",
    "emoji-quite",
    "emoji-really",
    "emoji-sad",
    "emoji-satisfied",
    "emoji-sing-left",
    "emoji-sing-left-note",
    "emoji-sing-right",
    "emoji-sing-right-note",
    "emoji-surprise",
    "emoji-surprise-alt",
    "emoji-talking-angry",
    "emoji-talking-happy",
    "emoji-think-left",
    "emoji-think-right",
    "empty-page",
    "energy-usage-window",
    "enlarge",
    "erase",
    "ethereum-circle",
    "ethereum-rotate-out",
    "euro",
    "euro-square",
    "ev-charge",
    "ev-charge-alt",
    "ev-plug",
    "ev-plug-charging",
    "ev-plug-xmark",
    "ev-station",
    "ev-tag",
    "exclude",
    "expand",
    "expand-lines",
    "extrude",
    "eye",
    "eye-closed",
    "f-square",
    "face-3d-draft",
    "face-id",
    "facebook",
    "facebook-tag",
    "facetime",
    "farm",
    "fast-arrow-down",
    "fast-arrow-down-square",
    "fast-arrow-left",
    "fast-arrow-left-square",
    "fast-arrow-right",
    "fast-arrow-right-square",
    "fast-arrow-up",
    "fast-arrow-up-square",
    "fast-down-circle",
    "fast-left-circle",
    "fast-right-circle",
    "fast-up-circle",
    "favourite-book",
    "favourite-window",
    "female",
    "figma",
    "file-not-found",
    "fill-color",
    "fillet-3d",
    "filter",
    "filter-alt",
    "filter-list",
    "filter-list-circle",
    "finder",
    "fingerprint",
    "fingerprint-check-circle",
    "fingerprint-circle",
    "fingerprint-lock-circle",
    "fingerprint-scan",
    "fingerprint-square",
    "fingerprint-window",
    "fingerprint-xmark-circle",
    "fire-flame",
    "fish",
    "fishing",
    "flare",
    "flash",
    "flash-off",
    "flask",
    "flip",
    "flip-reverse",
    "floppy-disk",
    "floppy-disk-arrow-in",
    "floppy-disk-arrow-out",
    "flower",
    "fog",
    "folder",
    "folder-minus",
    "folder-plus",
    "folder-settings",
    "folder-warning",
    "font-question",
    "football",
    "football-ball",
    "forward",
    "forward-15-seconds",
    "forward-message",
    "frame",
    "frame-alt",
    "frame-alt-empty",
    "frame-minus-in",
    "frame-plus-in",
    "frame-select",
    "frame-simple",
    "frame-tool",
    "fridge",
    "fx",
    "fx-tag",
    "gamepad",
    "garage",
    "gas",
    "gas-tank",
    "gas-tank-droplet",
    "gif-format",
    "gift",
    "git",
    "git-branch",
    "git-cherry-pick-commit",
    "git-commit",
    "git-compare",
    "git-fork",
    "git-merge",
    "git-pull-request",
    "git-pull-request-closed",
    "github",
    "github-circle",
    "gitlab-full",
    "glass-empty",
    "glass-fragile",
    "glass-half",
    "glass-half-alt",
    "glasses",
    "globe",
    "golf",
    "google",
    "google-circle",
    "google-docs",
    "google-drive",
    "google-drive-check",
    "google-drive-sync",
    "google-drive-warning",
    "google-home",
    "google-one",
    "gps",
    "graduation-cap",
    "graph-down",
    "graph-up",
    "grid-minus",
    "grid-plus",
    "grid-xmark",
    "group",
    "gym",
    "h-square",
    "half-cookie",
    "half-moon",
    "hammer",
    "hand-brake",
    "hand-card",
    "hand-cash",
    "hand-contactless",
    "handbag",
    "hard-drive",
    "hashtag",
    "hat",
    "hd",
    "hd-display",
    "hdr",
    "headset",
    "headset-bolt",
    "headset-help",
    "headset-warning",
    "health-shield",
    "healthcare",
    "heart",
    "heart-arrow-down",
    "heating-square",
    "heavy-rain",
    "help-circle",
    "help-square",
    "heptagon",
    "hexagon",
    "hexagon-dice",
    "hexagon-plus",
    "historic-shield",
    "historic-shield-alt",
    "home",
    "home-alt",
    "home-alt-slim",
    "home-alt-slim-horiz",
    "home-hospital",
    "home-sale",
    "home-secure",
    "home-shield",
    "home-simple",
    "home-simple-door",
    "home-table",
    "home-temperature-in",
    "home-temperature-out",
    "home-user",
    "horiz-distribution-left",
    "horiz-distribution-right",
    "horizontal-merge",
    "horizontal-split",
    "hospital",
    "hospital-circle",
    "hot-air-balloon",
    "hourglass",
    "house-rooms",
    "html5",
    "ice-cream",
    "iconoir",
    "import",
    "inclination",
    "industry",
    "infinite",
    "info-circle",
    "input-field",
    "input-output",
    "input-search",
    "instagram",
    "internet",
    "intersect",
    "intersect-alt",
    "ios-settings",
    "ip-address-tag",
    "iris-scan",
    "italic",
    "italic-square",
    "jellyfish",
    "journal",
    "journal-page",
    "jpeg-format",
    "jpg-format",
    "kanban-board",
    "key",
    "key-back",
    "key-command",
    "key-minus",
    "key-plus",
    "key-xmark",
    "keyframe",
    "keyframe-align-center",
    "keyframe-align-horizontal",
    "keyframe-align-vertical",
    "keyframe-minus",
    "keyframe-minus-in",
    "keyframe-plus",
    "keyframe-plus-in",
    "keyframe-position",
    "keyframes",
    "keyframes-couple",
    "keyframes-minus",
    "keyframes-plus",
    "label",
    "lamp",
    "language",
    "laptop",
    "laptop-charging",
    "laptop-dev-mode",
    "laptop-fix",
    "laptop-warning",
    "layout-left",
    "layout-right",
    "leaderboard",
    "leaderboard-star",
    "leaf",
    "learning",
    "lens",
    "lens-plus",
    "lifebelt",
    "light-bulb",
    "light-bulb-off",
    "light-bulb-on",
    "line-space",
    "linear",
    "link",
    "link-slash",
    "link-xmark",
    "linkedin",
    "linux",
    "list",
    "list-select",
    "litecoin-circle",
    "litecoin-rotate-out",
    "lock",
    "lock-slash",
    "lock-square",
    "loft-3d",
    "log-in",
    "log-no-access",
    "log-out",
    "long-arrow-down-left",
    "long-arrow-down-right",
    "long-arrow-left-down",
    "long-arrow-left-up",
    "long-arrow-right-down",
    "long-arrow-right-up",
    "long-arrow-up-left",
    "long-arrow-up-right",
    "lot-of-cash",
    "lullaby",
    "mac-control-key",
    "mac-dock",
    "mac-option-key",
    "mac-os-window",
    "magic-wand",
    "magnet",
    "magnet-energy",
    "mail",
    "mail-in",
    "mail-open",
    "mail-out",
    "male",
    "map",
    "map-pin",
    "map-pin-minus",
    "map-pin-plus",
    "map-pin-xmark",
    "map-xmark",
    "maps-arrow",
    "maps-arrow-diagonal",
    "maps-arrow-xmark",
    "maps-go-straight",
    "maps-turn-back",
    "maps-turn-left",
    "maps-turn-right",
    "mask-square",
    "mastercard-card",
    "mastodon",
    "math-book",
    "maximize",
    "medal",
    "medal-1st",
    "media-image",
    "media-image-folder",
    "media-image-list",
    "media-image-plus",
    "media-image-xmark",
    "media-video",
    "media-video-folder",
    "media-video-list",
    "media-video-plus",
    "media-video-xmark",
    "medium",
    "megaphone",
    "menu",
    "menu-scale",
    "message",
    "message-alert",
    "message-text",
    "meter-arrow-down-right",
    "metro",
    "microphone",
    "microphone-check",
    "microphone-minus",
    "microphone-mute",
    "microphone-plus",
    "microphone-speaking",
    "microphone-warning",
    "microscope",
    "minus",
    "minus-circle",
    "minus-hexagon",
    "minus-square",
    "minus-square-dashed",
    "mirror",
    "mobile-dev-mode",
    "mobile-fingerprint",
    "mobile-voice",
    "modern-tv",
    "modern-tv-4k",
    "money-square",
    "moon-sat",
    "more-horiz",
    "more-horiz-circle",
    "more-vert",
    "more-vert-circle",
    "motorcycle",
    "mouse-button-left",
    "mouse-button-right",
    "mouse-scroll-wheel",
    "movie",
    "mpeg-format",
    "multi-bubble",
    "multi-mac-os-window",
    "multi-window",
    "multiple-pages",
    "multiple-pages-empty",
    "multiple-pages-minus",
    "multiple-pages-plus",
    "multiple-pages-xmark",
    "music-double-note",
    "music-double-note-plus",
    "music-note",
    "music-note-plus",
    "n-square",
    "nav-arrow-down",
    "nav-arrow-left",
    "nav-arrow-right",
    "nav-arrow-up",
    "navigator",
    "navigator-alt",
    "neighbourhood",
    "network",
    "network-left",
    "network-reverse",
    "network-right",
    "new-tab",
    "nintendo-switch",
    "no-smoking-circle",
    "non-binary",
    "notes",
    "npm",
    "npm-square",
    "number-0-square",
    "number-1-square",
    "number-2-square",
    "number-3-square",
    "number-4-square",
    "number-5-square",
    "number-6-square",
    "number-7-square",
    "number-8-square",
    "number-9-square",
    "numbered-list-left",
    "numbered-list-right",
    "o-square",
    "octagon",
    "off-tag",
    "oil-industry",
    "okrs",
    "on-tag",
    "one-finger-select-hand-gesture",
    "one-point-circle",
    "open-book",
    "open-in-browser",
    "open-in-window",
    "open-new-window",
    "open-select-hand-gesture",
    "open-vpn",
    "orange-half",
    "orange-slice",
    "orange-slice-alt",
    "organic-food",
    "organic-food-square",
    "orthogonal-view",
    "package",
    "package-lock",
    "packages",
    "pacman",
    "page",
    "page-down",
    "page-edit",
    "page-flip",
    "page-left",
    "page-minus",
    "page-minus-in",
    "page-plus",
    "page-plus-in",
    "page-right",
    "page-search",
    "page-star",
    "page-up",
    "palette",
    "panorama-enlarge",
    "panorama-reduce",
    "pants",
    "pants-pockets",
    "parking",
    "password-check",
    "password-cursor",
    "password-xmark",
    "paste-clipboard",
    "path-arrow",
    "pause",
    "pause-window",
    "paypal",
    "pc-check",
    "pc-firewall",
    "pc-mouse",
    "pc-no-entry",
    "pc-warning",
    "peace-hand",
    "peerlist",
    "pen-connect-bluetooth",
    "pen-connect-wifi",
    "pen-tablet",
    "pen-tablet-connect-usb",
    "pen-tablet-connect-wifi",
    "pentagon",
    "people-tag",
    "percent-rotate-out",
    "percentage",
    "percentage-circle",
    "percentage-square",
    "perspective-view",
    "pharmacy-cross-circle",
    "pharmacy-cross-tag",
    "phone",
    "phone-disabled",
    "phone-income",
    "phone-minus",
    "phone-outcome",
    "phone-paused",
    "phone-plus",
    "phone-xmark",
    "piggy-bank",
    "pillow",
    "pin",
    "pin-slash",
    "pine-tree",
    "pinterest",
    "pipe-3d",
    "pizza-slice",
    "planet",
    "planet-alt",
    "planet-sat",
    "planimetry",
    "play",
    "playlist",
    "playlist-play",
    "playlist-plus",
    "playstation-gamepad",
    "plug-type-a",
    "plug-type-c",
    "plug-type-g",
    "plug-type-l",
    "plus",
    "plus-circle",
    "plus-square",
    "plus-square-dashed",
    "png-format",
    "pocket",
    "podcast",
    "pokeball",
    "polar-sh",
    "position",
    "position-align",
    "post",
    "potion",
    "pound",
    "precision-tool",
    "presentation",
    "printer",
    "printing-page",
    "priority-down",
    "priority-high",
    "priority-medium",
    "priority-up",
    "privacy-policy",
    "private-wifi",
    "profile-circle",
    "prohibition",
    "project-curve-3d",
    "puzzle",
    "qr-code",
    "question-mark",
    "quote",
    "quote-message",
    "radiation",
    "radius",
    "rain",
    "raw-format",
    "receive-dollars",
    "receive-euros",
    "receive-pounds",
    "receive-yens",
    "redo",
    "redo-action",
    "redo-circle",
    "reduce",
    "refresh",
    "refresh-circle",
    "refresh-double",
    "reload-window",
    "reminder-hand-gesture",
    "repeat",
    "repeat-once",
    "reply",
    "reply-to-message",
    "report-columns",
    "reports",
    "repository",
    "restart",
    "rewind",
    "rhombus",
    "rhombus-arrow-right",
    "rings",
    "rocket",
    "rook",
    "rotate-camera-left",
    "rotate-camera-right",
    "round-flask",
    "rounded-mirror",
    "rss-feed",
    "rss-feed-tag",
    "rubik-cube",
    "ruler",
    "ruler-arrows",
    "ruler-combine",
    "ruler-minus",
    "ruler-plus",
    "running",
    "safari",
    "safe",
    "safe-arrow-left",
    "safe-arrow-right",
    "safe-open",
    "sandals",
    "scale-frame-enlarge",
    "scale-frame-reduce",
    "scan-barcode",
    "scan-qr-code",
    "scanning",
    "scarf",
    "scissor",
    "scissor-alt",
    "screenshot",
    "sea-and-sun",
    "sea-waves",
    "search",
    "search-engine",
    "search-window",
    "secure-window",
    "security-pass",
    "select-edge-3d",
    "select-face-3d",
    "select-point-3d",
    "select-window",
    "selective-tool",
    "send",
    "send-diagonal",
    "send-dollars",
    "send-euros",
    "send-mail",
    "send-pounds",
    "send-yens",
    "server",
    "server-connection",
    "settings",
    "settings-profiles",
    "share-android",
    "share-ios",
    "shield",
    "shield-alert",
    "shield-alt",
    "shield-broken",
    "shield-check",
    "shield-download",
    "shield-eye",
    "shield-loading",
    "shield-minus",
    "shield-plus-in",
    "shield-question",
    "shield-search",
    "shield-upload",
    "shield-xmark",
    "shirt",
    "shirt-tank-top",
    "shop",
    "shop-four-tiles",
    "shop-four-tiles-window",
    "shop-window",
    "shopping-bag",
    "shopping-bag-arrow-down",
    "shopping-bag-arrow-up",
    "shopping-bag-check",
    "shopping-bag-minus",
    "shopping-bag-plus",
    "shopping-bag-pocket",
    "shopping-bag-warning",
    "shopping-code",
    "shopping-code-check",
    "shopping-code-xmark",
    "short-pants",
    "short-pants-pockets",
    "shortcut-square",
    "shuffle",
    "sidebar-collapse",
    "sidebar-expand",
    "sigma-function",
    "simple-cart",
    "sine-wave",
    "single-tap-gesture",
    "skateboard",
    "skateboarding",
    "skip-next",
    "skip-prev",
    "slash",
    "slash-square",
    "sleeper-chair",
    "slips",
    "small-lamp",
    "small-lamp-alt",
    "smartphone-device",
    "smoking",
    "snapchat",
    "snow",
    "snow-flake",
    "soap",
    "soccer-ball",
    "sofa",
    "soil",
    "soil-alt",
    "sort",
    "sort-down",
    "sort-up",
    "sound-high",
    "sound-low",
    "sound-min",
    "sound-off",
    "spades",
    "spark",
    "sparks",
    "sphere",
    "spiral",
    "split-area",
    "split-square-dashed",
    "spock-hand-gesture",
    "spotify",
    "square",
    "square-3d-corner-to-corner",
    "square-3d-from-center",
    "square-3d-three-points",
    "square-cursor",
    "square-dashed",
    "square-wave",
    "stackoverflow",
    "star",
    "star-dashed",
    "star-half-dashed",
    "stat-down",
    "stat-up",
    "stats-down-square",
    "stats-report",
    "stats-up-square",
    "strategy",
    "stretching",
    "strikethrough",
    "stroller",
    "style-border",
    "submit-document",
    "substract",
    "suggestion",
    "suitcase",
    "sun-light",
    "svg-format",
    "sweep-3d",
    "swimming",
    "swipe-down-gesture",
    "swipe-left-gesture",
    "swipe-right-gesture",
    "swipe-two-fingers-down-gesture",
    "swipe-two-fingers-left-gesture",
    "swipe-two-fingers-right-gesture",
    "swipe-two-fingers-up-gesture",
    "swipe-up-gesture",
    "switch-off",
    "switch-on",
    "system-restart",
    "system-shut",
    "table",
    "table-2-columns",
    "table-rows",
    "task-list",
    "telegram",
    "telegram-circle",
    "temperature-down",
    "temperature-high",
    "temperature-low",
    "temperature-up",
    "tennis-ball",
    "tennis-ball-alt",
    "terminal",
    "terminal-tag",
    "test-tube",
    "text",
    "text-arrows-up-down",
    "text-box",
    "text-magnifying-glass",
    "text-size",
    "text-square",
    "threads",
    "three-points-circle",
    "three-stars",
    "thumbs-down",
    "thumbs-up",
    "thunderstorm",
    "tif-format",
    "tiff-format",
    "tiktok",
    "time-zone",
    "timer",
    "timer-off",
    "tools",
    "tournament",
    "tower",
    "tower-check",
    "tower-no-access",
    "tower-warning",
    "trademark",
    "train",
    "tram",
    "transition-down",
    "transition-left",
    "transition-right",
    "transition-up",
    "translate",
    "trash",
    "treadmill",
    "tree",
    "trekking",
    "trello",
    "triangle",
    "triangle-flag",
    "triangle-flag-circle",
    "triangle-flag-two-stripes",
    "trophy",
    "truck",
    "truck-green",
    "truck-length",
    "tunnel",
    "tv",
    "tv-fix",
    "tv-warning",
    "twitter",
    "two-points-circle",
    "two-seater-sofa",
    "type",
    "u-turn-arrow-left",
    "u-turn-arrow-right",
    "umbrella",
    "underline",
    "underline-square",
    "undo",
    "undo-action",
    "undo-circle",
    "union",
    "union-alt",
    "union-horiz-alt",
    "unity",
    "unity-5",
    "unjoin-3d",
    "upload",
    "upload-data-window",
    "upload-square",
    "usb",
    "user",
    "user-badge-check",
    "user-bag",
    "user-cart",
    "user-circle",
    "user-crown",
    "user-love",
    "user-plus",
    "user-scan",
    "user-square",
    "user-star",
    "user-xmark",
    "vegan",
    "vegan-circle",
    "vegan-square",
    "vehicle-green",
    "vertical-merge",
    "vertical-split",
    "vials",
    "video-camera",
    "video-camera-off",
    "video-projector",
    "view-360",
    "view-columns-2",
    "view-columns-3",
    "view-grid",
    "view-structure-down",
    "view-structure-up",
    "voice",
    "voice-check",
    "voice-circle",
    "voice-lock-circle",
    "voice-scan",
    "voice-square",
    "voice-xmark",
    "vr-tag",
    "vue-js",
    "waist",
    "walking",
    "wallet",
    "warning-circle",
    "warning-hexagon",
    "warning-square",
    "warning-triangle",
    "warning-window",
    "wash",
    "washing-machine",
    "watering-soil",
    "web-window",
    "web-window-energy-consumption",
    "web-window-xmark",
    "webp-format",
    "weight",
    "weight-alt",
    "whatsapp",
    "white-flag",
    "wifi",
    "wifi-off",
    "wifi-signal-none",
    "wifi-tag",
    "wifi-warning",
    "wifi-xmark",
    "wind",
    "window-check",
    "window-lock",
    "window-no-access",
    "window-tabs",
    "window-xmark",
    "windows",
    "wolf",
    "wrap-text",
    "wrench",
    "wristwatch",
    "www",
    "x",
    "x-square",
    "xbox-a",
    "xbox-b",
    "xbox-x",
    "xbox-y",
    "xmark",
    "xmark-circle",
    "xmark-square",
    "xray-view",
    "y-square",
    "yelp",
    "yen",
    "yen-square",
    "yoga",
    "youtube",
    "z-square",
    "zoom-in",
    "zoom-out",
];

pub const META: super::IconPackMeta = super::IconPackMeta {
    pack: super::IconPack::Iconoir,
    upstream: "https://github.com/iconoir-icons/iconoir",
    license_id: "MIT",
    icon_count: 1671,
    styles: &["regular", "solid"],
};

pub const Accessibility: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "accessibility", "regular");
pub const AccessibilitySign: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "accessibility-sign", "regular");
pub const AccessibilityTech: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "accessibility-tech", "regular");
pub const Activity: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "activity", "regular");
pub const AdobeAfterEffects: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "adobe-after-effects", "regular");
pub const AdobeIllustrator: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "adobe-illustrator", "regular");
pub const AdobeIndesign: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "adobe-indesign", "regular");
pub const AdobeLightroom: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "adobe-lightroom", "regular");
pub const AdobePhotoshop: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "adobe-photoshop", "regular");
pub const AdobeXd: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "adobe-xd", "regular");
pub const AfricanTree: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "african-tree", "regular");
pub const Agile: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "agile", "regular");
pub const AirConditioner: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "air-conditioner", "regular");
pub const Airplane: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "airplane", "regular");
pub const AirplaneHelix: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "airplane-helix", "regular");
pub const AirplaneHelix45deg: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "airplane-helix-45deg", "regular");
pub const AirplaneOff: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "airplane-off", "regular");
pub const AirplaneRotation: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "airplane-rotation", "regular");
pub const Airplay: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "airplay", "regular");
pub const Alarm: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "alarm", "regular");
pub const Album: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "album", "regular");
pub const AlbumCarousel: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "album-carousel", "regular");
pub const AlbumList: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "album-list", "regular");
pub const AlbumOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "album-open", "regular");
pub const AlignBottomBox: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-bottom-box", "regular");
pub const AlignCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-center", "regular");
pub const AlignHorizontalCenters: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-horizontal-centers", "regular");
pub const AlignHorizontalSpacing: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-horizontal-spacing", "regular");
pub const AlignJustify: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-justify", "regular");
pub const AlignLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-left", "regular");
pub const AlignLeftBox: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-left-box", "regular");
pub const AlignRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-right", "regular");
pub const AlignRightBox: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-right-box", "regular");
pub const AlignTopBox: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-top-box", "regular");
pub const AlignVerticalCenters: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-vertical-centers", "regular");
pub const AlignVerticalSpacing: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-vertical-spacing", "regular");
pub const AngleTool: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "angle-tool", "regular");
pub const Antenna: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "antenna", "regular");
pub const AntennaOff: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "antenna-off", "regular");
pub const AntennaSignal: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "antenna-signal", "regular");
pub const AntennaSignalTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "antenna-signal-tag", "regular");
pub const AppNotification: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "app-notification", "regular");
pub const AppStore: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "app-store", "regular");
pub const AppWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "app-window", "regular");
pub const Apple: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "apple", "regular");
pub const AppleHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "apple-half", "regular");
pub const AppleImac2021: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "apple-imac-2021", "regular");
pub const AppleImac2021Side: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "apple-imac-2021-side", "regular");
pub const AppleMac: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "apple-mac", "regular");
pub const AppleShortcuts: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "apple-shortcuts", "regular");
pub const AppleSwift: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "apple-swift", "regular");
pub const AppleWallet: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "apple-wallet", "regular");
pub const ArTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ar-tag", "regular");
pub const Arc3d: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arc-3d", "regular");
pub const Arc3dCenterPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arc-3d-center-point", "regular");
pub const Arcade: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arcade", "regular");
pub const Archery: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "archery", "regular");
pub const ArcheryMatch: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "archery-match", "regular");
pub const Archive: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "archive", "regular");
pub const AreaSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "area-search", "regular");
pub const ArrowArchery: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-archery", "regular");
pub const ArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down", "regular");
pub const ArrowDownCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-circle", "regular");
pub const ArrowDownLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-left", "regular");
pub const ArrowDownLeftCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-left-circle", "regular");
pub const ArrowDownLeftSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-left-square", "regular");
pub const ArrowDownRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-right", "regular");
pub const ArrowDownRightCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-right-circle", "regular");
pub const ArrowDownRightSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-right-square", "regular");
pub const ArrowDownTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-tag", "regular");
pub const ArrowEmailForward: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-email-forward", "regular");
pub const ArrowEnlargeTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-enlarge-tag", "regular");
pub const ArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-left", "regular");
pub const ArrowLeftCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-left-circle", "regular");
pub const ArrowLeftTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-left-tag", "regular");
pub const ArrowReduceTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-reduce-tag", "regular");
pub const ArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-right", "regular");
pub const ArrowRightCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-right-circle", "regular");
pub const ArrowRightTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-right-tag", "regular");
pub const ArrowSeparate: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-separate", "regular");
pub const ArrowSeparateVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-separate-vertical", "regular");
pub const ArrowUnion: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-union", "regular");
pub const ArrowUnionVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-union-vertical", "regular");
pub const ArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up", "regular");
pub const ArrowUpCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-circle", "regular");
pub const ArrowUpLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-left", "regular");
pub const ArrowUpLeftCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-left-circle", "regular");
pub const ArrowUpLeftSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-left-square", "regular");
pub const ArrowUpRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-right", "regular");
pub const ArrowUpRightCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-right-circle", "regular");
pub const ArrowUpRightSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-right-square", "regular");
pub const ArrowUpTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-tag", "regular");
pub const ArrowsUpFromLine: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrows-up-from-line", "regular");
pub const Asana: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "asana", "regular");
pub const Asterisk: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "asterisk", "regular");
pub const AtSign: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "at-sign", "regular");
pub const AtSignCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "at-sign-circle", "regular");
pub const Atom: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "atom", "regular");
pub const Attachment: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "attachment", "regular");
pub const AugmentedReality: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "augmented-reality", "regular");
pub const AutoFlash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "auto-flash", "regular");
pub const AviFormat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "avi-format", "regular");
pub const Axes: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "axes", "regular");
pub const Backward15Seconds: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "backward-15-seconds", "regular");
pub const BadgeCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "badge-check", "regular");
pub const Bag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bag", "regular");
pub const Balcony: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "balcony", "regular");
pub const Bank: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bank", "regular");
pub const Barcode: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "barcode", "regular");
pub const Basketball: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "basketball", "regular");
pub const BasketballField: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "basketball-field", "regular");
pub const Bathroom: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bathroom", "regular");
pub const Battery25: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "battery-25", "regular");
pub const Battery50: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "battery-50", "regular");
pub const Battery75: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "battery-75", "regular");
pub const BatteryCharging: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "battery-charging", "regular");
pub const BatteryEmpty: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "battery-empty", "regular");
pub const BatteryFull: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "battery-full", "regular");
pub const BatteryIndicator: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "battery-indicator", "regular");
pub const BatterySlash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "battery-slash", "regular");
pub const BatteryWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "battery-warning", "regular");
pub const Bbq: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bbq", "regular");
pub const BeachBag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "beach-bag", "regular");
pub const Bed: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bed", "regular");
pub const BedReady: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bed-ready", "regular");
pub const Behance: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "behance", "regular");
pub const BehanceTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "behance-tag", "regular");
pub const Bell: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bell", "regular");
pub const BellNotification: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bell-notification", "regular");
pub const BellOff: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bell-off", "regular");
pub const Bicycle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bicycle", "regular");
pub const Bin: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bin", "regular");
pub const BinFull: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bin-full", "regular");
pub const BinHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bin-half", "regular");
pub const BinMinusIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bin-minus-in", "regular");
pub const BinPlusIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bin-plus-in", "regular");
pub const Binocular: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "binocular", "regular");
pub const BirthdayCake: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "birthday-cake", "regular");
pub const Bishop: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bishop", "regular");
pub const Bitbucket: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bitbucket", "regular");
pub const BitcoinCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bitcoin-circle", "regular");
pub const BitcoinRotateOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bitcoin-rotate-out", "regular");
pub const Bluetooth: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bluetooth", "regular");
pub const BluetoothTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bluetooth-tag", "regular");
pub const Bold: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bold", "regular");
pub const BoldSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bold-square", "regular");
pub const Bonfire: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bonfire", "regular");
pub const Book: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "book", "regular");
pub const BookLock: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "book-lock", "regular");
pub const BookStack: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "book-stack", "regular");
pub const Bookmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bookmark", "regular");
pub const BookmarkBook: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bookmark-book", "regular");
pub const BookmarkCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bookmark-circle", "regular");
pub const BorderBl: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "border-bl", "regular");
pub const BorderBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "border-bottom", "regular");
pub const BorderBr: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "border-br", "regular");
pub const BorderInner: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "border-inner", "regular");
pub const BorderLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "border-left", "regular");
pub const BorderOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "border-out", "regular");
pub const BorderRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "border-right", "regular");
pub const BorderTl: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "border-tl", "regular");
pub const BorderTop: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "border-top", "regular");
pub const BorderTr: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "border-tr", "regular");
pub const BounceLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bounce-left", "regular");
pub const BounceRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bounce-right", "regular");
pub const BowlingBall: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bowling-ball", "regular");
pub const Box: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "box", "regular");
pub const Box3dCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "box-3d-center", "regular");
pub const Box3dPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "box-3d-point", "regular");
pub const Box3dThreePoints: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "box-3d-three-points", "regular");
pub const BoxIso: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "box-iso", "regular");
pub const BoxingGlove: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "boxing-glove", "regular");
pub const Brain: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "brain", "regular");
pub const BrainElectricity: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "brain-electricity", "regular");
pub const BrainResearch: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "brain-research", "regular");
pub const BrainWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "brain-warning", "regular");
pub const BreadSlice: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bread-slice", "regular");
pub const Bridge3d: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bridge-3d", "regular");
pub const BridgeSurface: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bridge-surface", "regular");
pub const BrightCrown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bright-crown", "regular");
pub const BrightStar: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bright-star", "regular");
pub const Brightness: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "brightness", "regular");
pub const BrightnessWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "brightness-window", "regular");
pub const BubbleDownload: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bubble-download", "regular");
pub const BubbleIncome: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bubble-income", "regular");
pub const BubbleOutcome: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bubble-outcome", "regular");
pub const BubbleSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bubble-search", "regular");
pub const BubbleStar: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bubble-star", "regular");
pub const BubbleUpload: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bubble-upload", "regular");
pub const BubbleWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bubble-warning", "regular");
pub const BubbleXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bubble-xmark", "regular");
pub const Bug: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bug", "regular");
pub const Building: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "building", "regular");
pub const Bus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bus", "regular");
pub const BusGreen: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bus-green", "regular");
pub const BusStop: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bus-stop", "regular");
pub const CSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "c-square", "regular");
pub const CableTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cable-tag", "regular");
pub const Calculator: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calculator", "regular");
pub const Calendar: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar", "regular");
pub const CalendarArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-arrow-down", "regular");
pub const CalendarArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-arrow-up", "regular");
pub const CalendarCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-check", "regular");
pub const CalendarMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-minus", "regular");
pub const CalendarPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-plus", "regular");
pub const CalendarRotate: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-rotate", "regular");
pub const CalendarXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-xmark", "regular");
pub const Camera: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "camera", "regular");
pub const CandlestickChart: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "candlestick-chart", "regular");
pub const Car: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "car", "regular");
pub const CardLock: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "card-lock", "regular");
pub const CardNoAccess: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "card-no-access", "regular");
pub const CardReader: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "card-reader", "regular");
pub const CardShield: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "card-shield", "regular");
pub const CardWallet: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "card-wallet", "regular");
pub const Cart: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cart", "regular");
pub const CartAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cart-alt", "regular");
pub const CartMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cart-minus", "regular");
pub const CartPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cart-plus", "regular");
pub const Cash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cash", "regular");
pub const Cell2x2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cell-2x2", "regular");
pub const Cellar: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cellar", "regular");
pub const CenterAlign: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "center-align", "regular");
pub const ChatBubble: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble", "regular");
pub const ChatBubbleCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble-check", "regular");
pub const ChatBubbleEmpty: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble-empty", "regular");
pub const ChatBubbleQuestion: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble-question", "regular");
pub const ChatBubbleTranslate: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble-translate", "regular");
pub const ChatBubbleWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble-warning", "regular");
pub const ChatBubbleXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble-xmark", "regular");
pub const ChatLines: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-lines", "regular");
pub const ChatMinusIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-minus-in", "regular");
pub const ChatPlusIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-plus-in", "regular");
pub const Check: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "check", "regular");
pub const CheckCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "check-circle", "regular");
pub const CheckSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "check-square", "regular");
pub const Chocolate: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chocolate", "regular");
pub const Chromecast: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chromecast", "regular");
pub const ChromecastActive: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chromecast-active", "regular");
pub const Church: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "church", "regular");
pub const ChurchSide: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "church-side", "regular");
pub const CigaretteSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cigarette-slash", "regular");
pub const CinemaOld: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cinema-old", "regular");
pub const Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "circle", "regular");
pub const CircleSpark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "circle-spark", "regular");
pub const City: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "city", "regular");
pub const ClipboardCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "clipboard-check", "regular");
pub const Clock: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "clock", "regular");
pub const ClockRotateRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "clock-rotate-right", "regular");
pub const ClosedCaptionsTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "closed-captions-tag", "regular");
pub const Closet: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "closet", "regular");
pub const Cloud: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cloud", "regular");
pub const CloudBookmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cloud-bookmark", "regular");
pub const CloudCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cloud-check", "regular");
pub const CloudDesync: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cloud-desync", "regular");
pub const CloudDownload: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cloud-download", "regular");
pub const CloudSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cloud-square", "regular");
pub const CloudSunny: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cloud-sunny", "regular");
pub const CloudSync: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cloud-sync", "regular");
pub const CloudUpload: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cloud-upload", "regular");
pub const CloudXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cloud-xmark", "regular");
pub const Code: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "code", "regular");
pub const CodeBrackets: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "code-brackets", "regular");
pub const CodeBracketsSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "code-brackets-square", "regular");
pub const Codepen: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "codepen", "regular");
pub const CoffeeCup: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "coffee-cup", "regular");
pub const CoinSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "coin-slash", "regular");
pub const Coins: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "coins", "regular");
pub const CoinsSwap: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "coins-swap", "regular");
pub const CollageFrame: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "collage-frame", "regular");
pub const Collapse: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "collapse", "regular");
pub const ColorFilter: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "color-filter", "regular");
pub const ColorPicker: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "color-picker", "regular");
pub const ColorWheel: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "color-wheel", "regular");
pub const Combine: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "combine", "regular");
pub const Commodity: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "commodity", "regular");
pub const Community: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "community", "regular");
pub const CompAlignBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "comp-align-bottom", "regular");
pub const CompAlignLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "comp-align-left", "regular");
pub const CompAlignRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "comp-align-right", "regular");
pub const CompAlignTop: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "comp-align-top", "regular");
pub const CompactDisc: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "compact-disc", "regular");
pub const Compass: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "compass", "regular");
pub const Component: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "component", "regular");
pub const Compress: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "compress", "regular");
pub const CompressLines: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "compress-lines", "regular");
pub const Computer: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "computer", "regular");
pub const ConstrainedSurface: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "constrained-surface", "regular");
pub const Consumable: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "consumable", "regular");
pub const Contactless: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "contactless", "regular");
pub const ControlSlider: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "control-slider", "regular");
pub const Cookie: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cookie", "regular");
pub const CoolingSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cooling-square", "regular");
pub const Copy: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "copy", "regular");
pub const Copyright: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "copyright", "regular");
pub const CornerBottomLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "corner-bottom-left", "regular");
pub const CornerBottomRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "corner-bottom-right", "regular");
pub const CornerTopLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "corner-top-left", "regular");
pub const CornerTopRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "corner-top-right", "regular");
pub const Cpu: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cpu", "regular");
pub const CpuWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cpu-warning", "regular");
pub const CrackedEgg: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cracked-egg", "regular");
pub const CreativeCommons: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "creative-commons", "regular");
pub const CreditCard: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "credit-card", "regular");
pub const CreditCardSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "credit-card-slash", "regular");
pub const CreditCards: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "credit-cards", "regular");
pub const Crib: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "crib", "regular");
pub const Crop: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "crop", "regular");
pub const CropRotateBl: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "crop-rotate-bl", "regular");
pub const CropRotateBr: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "crop-rotate-br", "regular");
pub const CropRotateTl: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "crop-rotate-tl", "regular");
pub const CropRotateTr: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "crop-rotate-tr", "regular");
pub const Crown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "crown", "regular");
pub const CrownCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "crown-circle", "regular");
pub const Css3: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "css3", "regular");
pub const Cube: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cube", "regular");
pub const CubeBandage: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cube-bandage", "regular");
pub const CubeCutWithCurve: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cube-cut-with-curve", "regular");
pub const CubeDots: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cube-dots", "regular");
pub const CubeHole: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cube-hole", "regular");
pub const CubeReplaceFace: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cube-replace-face", "regular");
pub const CubeScan: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cube-scan", "regular");
pub const CursorPointer: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cursor-pointer", "regular");
pub const CurveArray: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "curve-array", "regular");
pub const Cut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cut", "regular");
pub const Cutlery: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cutlery", "regular");
pub const Cycling: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cycling", "regular");
pub const Cylinder: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cylinder", "regular");
pub const DashFlag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dash-flag", "regular");
pub const Dashboard: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dashboard", "regular");
pub const DashboardDots: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dashboard-dots", "regular");
pub const DashboardSpeed: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dashboard-speed", "regular");
pub const DataTransferBoth: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "data-transfer-both", "regular");
pub const DataTransferCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "data-transfer-check", "regular");
pub const DataTransferDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "data-transfer-down", "regular");
pub const DataTransferUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "data-transfer-up", "regular");
pub const DataTransferWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "data-transfer-warning", "regular");
pub const Database: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database", "regular");
pub const DatabaseBackup: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-backup", "regular");
pub const DatabaseCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-check", "regular");
pub const DatabaseExport: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-export", "regular");
pub const DatabaseMonitor: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-monitor", "regular");
pub const DatabaseRestore: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-restore", "regular");
pub const DatabaseScript: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-script", "regular");
pub const DatabaseScriptMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-script-minus", "regular");
pub const DatabaseScriptPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-script-plus", "regular");
pub const DatabaseSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-search", "regular");
pub const DatabaseSettings: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-settings", "regular");
pub const DatabaseStar: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-star", "regular");
pub const DatabaseStats: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-stats", "regular");
pub const DatabaseTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-tag", "regular");
pub const DatabaseWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-warning", "regular");
pub const DatabaseXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-xmark", "regular");
pub const DeCompress: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "de-compress", "regular");
pub const Delivery: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "delivery", "regular");
pub const DeliveryTruck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "delivery-truck", "regular");
pub const Depth: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "depth", "regular");
pub const DesignNib: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "design-nib", "regular");
pub const DesignPencil: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "design-pencil", "regular");
pub const Desk: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "desk", "regular");
pub const Developer: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "developer", "regular");
pub const DewPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dew-point", "regular");
pub const Dialpad: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dialpad", "regular");
pub const Diameter: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "diameter", "regular");
pub const DiceFive: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dice-five", "regular");
pub const DiceFour: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dice-four", "regular");
pub const DiceOne: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dice-one", "regular");
pub const DiceSix: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dice-six", "regular");
pub const DiceThree: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dice-three", "regular");
pub const DiceTwo: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dice-two", "regular");
pub const DimmerSwitch: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dimmer-switch", "regular");
pub const DirectorChair: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "director-chair", "regular");
pub const Discord: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "discord", "regular");
pub const Dishwasher: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dishwasher", "regular");
pub const Display4k: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "display-4k", "regular");
pub const Divide: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "divide", "regular");
pub const DivideThree: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "divide-three", "regular");
pub const Dna: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dna", "regular");
pub const Dns: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dns", "regular");
pub const DocMagnifyingGlass: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "doc-magnifying-glass", "regular");
pub const DocMagnifyingGlassIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "doc-magnifying-glass-in", "regular");
pub const DocStar: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "doc-star", "regular");
pub const DocStarIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "doc-star-in", "regular");
pub const DogecoinCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dogecoin-circle", "regular");
pub const DogecoinRotateOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dogecoin-rotate-out", "regular");
pub const Dollar: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dollar", "regular");
pub const DollarCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dollar-circle", "regular");
pub const DomoticWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "domotic-warning", "regular");
pub const Donate: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "donate", "regular");
pub const DotArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dot-arrow-down", "regular");
pub const DotArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dot-arrow-left", "regular");
pub const DotArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dot-arrow-right", "regular");
pub const DotArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dot-arrow-up", "regular");
pub const DotsGrid3x3: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dots-grid-3x3", "regular");
pub const DoubleCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "double-check", "regular");
pub const Download: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "download", "regular");
pub const DownloadCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "download-circle", "regular");
pub const DownloadDataWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "download-data-window", "regular");
pub const DownloadSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "download-square", "regular");
pub const Drag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drag", "regular");
pub const DragHandGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drag-hand-gesture", "regular");
pub const Drawer: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drawer", "regular");
pub const Dribbble: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dribbble", "regular");
pub const Drone: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drone", "regular");
pub const DroneChargeFull: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drone-charge-full", "regular");
pub const DroneChargeHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drone-charge-half", "regular");
pub const DroneChargeLow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drone-charge-low", "regular");
pub const DroneCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drone-check", "regular");
pub const DroneLanding: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drone-landing", "regular");
pub const DroneRefresh: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drone-refresh", "regular");
pub const DroneTakeOff: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drone-take-off", "regular");
pub const DroneXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drone-xmark", "regular");
pub const Droplet: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "droplet", "regular");
pub const DropletCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "droplet-check", "regular");
pub const DropletHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "droplet-half", "regular");
pub const DropletSnowFlakeIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "droplet-snow-flake-in", "regular");
pub const EaseCurveControlPoints: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ease-curve-control-points", "regular");
pub const EaseIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ease-in", "regular");
pub const EaseInControlPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ease-in-control-point", "regular");
pub const EaseInOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ease-in-out", "regular");
pub const EaseOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ease-out", "regular");
pub const EaseOutControlPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ease-out-control-point", "regular");
pub const EcologyBook: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ecology-book", "regular");
pub const Edit: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "edit", "regular");
pub const EditPencil: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "edit-pencil", "regular");
pub const Egg: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "egg", "regular");
pub const Eject: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "eject", "regular");
pub const ElectronicsChip: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "electronics-chip", "regular");
pub const ElectronicsTransistor: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "electronics-transistor", "regular");
pub const Elevator: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "elevator", "regular");
pub const Ellipse3d: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ellipse-3d", "regular");
pub const Ellipse3dThreePoints: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ellipse-3d-three-points", "regular");
pub const Emoji: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji", "regular");
pub const EmojiBall: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-ball", "regular");
pub const EmojiBlinkLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-blink-left", "regular");
pub const EmojiBlinkRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-blink-right", "regular");
pub const EmojiLookDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-look-down", "regular");
pub const EmojiLookLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-look-left", "regular");
pub const EmojiLookRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-look-right", "regular");
pub const EmojiLookUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-look-up", "regular");
pub const EmojiPuzzled: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-puzzled", "regular");
pub const EmojiQuite: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-quite", "regular");
pub const EmojiReally: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-really", "regular");
pub const EmojiSad: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-sad", "regular");
pub const EmojiSatisfied: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-satisfied", "regular");
pub const EmojiSingLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-sing-left", "regular");
pub const EmojiSingLeftNote: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-sing-left-note", "regular");
pub const EmojiSingRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-sing-right", "regular");
pub const EmojiSingRightNote: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-sing-right-note", "regular");
pub const EmojiSurprise: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-surprise", "regular");
pub const EmojiSurpriseAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-surprise-alt", "regular");
pub const EmojiTalkingAngry: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-talking-angry", "regular");
pub const EmojiTalkingHappy: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-talking-happy", "regular");
pub const EmojiThinkLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-think-left", "regular");
pub const EmojiThinkRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "emoji-think-right", "regular");
pub const EmptyPage: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "empty-page", "regular");
pub const EnergyUsageWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "energy-usage-window", "regular");
pub const Enlarge: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "enlarge", "regular");
pub const Erase: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "erase", "regular");
pub const EthereumCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ethereum-circle", "regular");
pub const EthereumRotateOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ethereum-rotate-out", "regular");
pub const Euro: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "euro", "regular");
pub const EuroSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "euro-square", "regular");
pub const EvCharge: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ev-charge", "regular");
pub const EvChargeAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ev-charge-alt", "regular");
pub const EvPlug: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ev-plug", "regular");
pub const EvPlugCharging: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ev-plug-charging", "regular");
pub const EvPlugXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ev-plug-xmark", "regular");
pub const EvStation: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ev-station", "regular");
pub const EvTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ev-tag", "regular");
pub const Exclude: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "exclude", "regular");
pub const Expand: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "expand", "regular");
pub const ExpandLines: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "expand-lines", "regular");
pub const Extrude: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "extrude", "regular");
pub const Eye: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "eye", "regular");
pub const EyeClosed: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "eye-closed", "regular");
pub const FSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "f-square", "regular");
pub const Face3dDraft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "face-3d-draft", "regular");
pub const FaceId: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "face-id", "regular");
pub const Facebook: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "facebook", "regular");
pub const FacebookTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "facebook-tag", "regular");
pub const Facetime: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "facetime", "regular");
pub const Farm: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "farm", "regular");
pub const FastArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-arrow-down", "regular");
pub const FastArrowDownSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-arrow-down-square", "regular");
pub const FastArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-arrow-left", "regular");
pub const FastArrowLeftSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-arrow-left-square", "regular");
pub const FastArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-arrow-right", "regular");
pub const FastArrowRightSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-arrow-right-square", "regular");
pub const FastArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-arrow-up", "regular");
pub const FastArrowUpSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-arrow-up-square", "regular");
pub const FastDownCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-down-circle", "regular");
pub const FastLeftCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-left-circle", "regular");
pub const FastRightCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-right-circle", "regular");
pub const FastUpCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-up-circle", "regular");
pub const FavouriteBook: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "favourite-book", "regular");
pub const FavouriteWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "favourite-window", "regular");
pub const Female: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "female", "regular");
pub const Figma: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "figma", "regular");
pub const FileNotFound: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "file-not-found", "regular");
pub const FillColor: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fill-color", "regular");
pub const Fillet3d: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fillet-3d", "regular");
pub const Filter: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "filter", "regular");
pub const FilterAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "filter-alt", "regular");
pub const FilterList: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "filter-list", "regular");
pub const FilterListCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "filter-list-circle", "regular");
pub const Finder: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "finder", "regular");
pub const Fingerprint: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fingerprint", "regular");
pub const FingerprintCheckCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fingerprint-check-circle", "regular");
pub const FingerprintCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fingerprint-circle", "regular");
pub const FingerprintLockCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fingerprint-lock-circle", "regular");
pub const FingerprintScan: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fingerprint-scan", "regular");
pub const FingerprintSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fingerprint-square", "regular");
pub const FingerprintWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fingerprint-window", "regular");
pub const FingerprintXmarkCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fingerprint-xmark-circle", "regular");
pub const FireFlame: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fire-flame", "regular");
pub const Fish: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fish", "regular");
pub const Fishing: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fishing", "regular");
pub const Flare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "flare", "regular");
pub const Flash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "flash", "regular");
pub const FlashOff: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "flash-off", "regular");
pub const Flask: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "flask", "regular");
pub const Flip: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "flip", "regular");
pub const FlipReverse: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "flip-reverse", "regular");
pub const FloppyDisk: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "floppy-disk", "regular");
pub const FloppyDiskArrowIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "floppy-disk-arrow-in", "regular");
pub const FloppyDiskArrowOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "floppy-disk-arrow-out", "regular");
pub const Flower: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "flower", "regular");
pub const Fog: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fog", "regular");
pub const Folder: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "folder", "regular");
pub const FolderMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "folder-minus", "regular");
pub const FolderPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "folder-plus", "regular");
pub const FolderSettings: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "folder-settings", "regular");
pub const FolderWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "folder-warning", "regular");
pub const FontQuestion: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "font-question", "regular");
pub const Football: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "football", "regular");
pub const FootballBall: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "football-ball", "regular");
pub const Forward: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "forward", "regular");
pub const Forward15Seconds: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "forward-15-seconds", "regular");
pub const ForwardMessage: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "forward-message", "regular");
pub const Frame: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "frame", "regular");
pub const FrameAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "frame-alt", "regular");
pub const FrameAltEmpty: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "frame-alt-empty", "regular");
pub const FrameMinusIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "frame-minus-in", "regular");
pub const FramePlusIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "frame-plus-in", "regular");
pub const FrameSelect: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "frame-select", "regular");
pub const FrameSimple: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "frame-simple", "regular");
pub const FrameTool: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "frame-tool", "regular");
pub const Fridge: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fridge", "regular");
pub const Fx: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fx", "regular");
pub const FxTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fx-tag", "regular");
pub const Gamepad: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "gamepad", "regular");
pub const Garage: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "garage", "regular");
pub const Gas: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "gas", "regular");
pub const GasTank: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "gas-tank", "regular");
pub const GasTankDroplet: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "gas-tank-droplet", "regular");
pub const GifFormat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "gif-format", "regular");
pub const Gift: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "gift", "regular");
pub const Git: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "git", "regular");
pub const GitBranch: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "git-branch", "regular");
pub const GitCherryPickCommit: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "git-cherry-pick-commit", "regular");
pub const GitCommit: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "git-commit", "regular");
pub const GitCompare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "git-compare", "regular");
pub const GitFork: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "git-fork", "regular");
pub const GitMerge: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "git-merge", "regular");
pub const GitPullRequest: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "git-pull-request", "regular");
pub const GitPullRequestClosed: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "git-pull-request-closed", "regular");
pub const Github: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "github", "regular");
pub const GithubCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "github-circle", "regular");
pub const GitlabFull: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "gitlab-full", "regular");
pub const GlassEmpty: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "glass-empty", "regular");
pub const GlassFragile: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "glass-fragile", "regular");
pub const GlassHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "glass-half", "regular");
pub const GlassHalfAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "glass-half-alt", "regular");
pub const Glasses: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "glasses", "regular");
pub const Globe: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "globe", "regular");
pub const Golf: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "golf", "regular");
pub const Google: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "google", "regular");
pub const GoogleCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "google-circle", "regular");
pub const GoogleDocs: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "google-docs", "regular");
pub const GoogleDrive: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "google-drive", "regular");
pub const GoogleDriveCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "google-drive-check", "regular");
pub const GoogleDriveSync: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "google-drive-sync", "regular");
pub const GoogleDriveWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "google-drive-warning", "regular");
pub const GoogleHome: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "google-home", "regular");
pub const GoogleOne: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "google-one", "regular");
pub const Gps: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "gps", "regular");
pub const GraduationCap: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "graduation-cap", "regular");
pub const GraphDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "graph-down", "regular");
pub const GraphUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "graph-up", "regular");
pub const GridMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "grid-minus", "regular");
pub const GridPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "grid-plus", "regular");
pub const GridXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "grid-xmark", "regular");
pub const Group: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "group", "regular");
pub const Gym: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "gym", "regular");
pub const HSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "h-square", "regular");
pub const HalfCookie: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "half-cookie", "regular");
pub const HalfMoon: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "half-moon", "regular");
pub const Hammer: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hammer", "regular");
pub const HandBrake: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hand-brake", "regular");
pub const HandCard: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hand-card", "regular");
pub const HandCash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hand-cash", "regular");
pub const HandContactless: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hand-contactless", "regular");
pub const Handbag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "handbag", "regular");
pub const HardDrive: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hard-drive", "regular");
pub const Hashtag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hashtag", "regular");
pub const Hat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hat", "regular");
pub const Hd: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hd", "regular");
pub const HdDisplay: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hd-display", "regular");
pub const Hdr: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hdr", "regular");
pub const Headset: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "headset", "regular");
pub const HeadsetBolt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "headset-bolt", "regular");
pub const HeadsetHelp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "headset-help", "regular");
pub const HeadsetWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "headset-warning", "regular");
pub const HealthShield: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "health-shield", "regular");
pub const Healthcare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "healthcare", "regular");
pub const Heart: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "heart", "regular");
pub const HeartArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "heart-arrow-down", "regular");
pub const HeatingSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "heating-square", "regular");
pub const HeavyRain: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "heavy-rain", "regular");
pub const HelpCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "help-circle", "regular");
pub const HelpSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "help-square", "regular");
pub const Heptagon: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "heptagon", "regular");
pub const Hexagon: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hexagon", "regular");
pub const HexagonDice: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hexagon-dice", "regular");
pub const HexagonPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hexagon-plus", "regular");
pub const HistoricShield: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "historic-shield", "regular");
pub const HistoricShieldAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "historic-shield-alt", "regular");
pub const Home: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home", "regular");
pub const HomeAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-alt", "regular");
pub const HomeAltSlim: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-alt-slim", "regular");
pub const HomeAltSlimHoriz: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-alt-slim-horiz", "regular");
pub const HomeHospital: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-hospital", "regular");
pub const HomeSale: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-sale", "regular");
pub const HomeSecure: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-secure", "regular");
pub const HomeShield: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-shield", "regular");
pub const HomeSimple: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-simple", "regular");
pub const HomeSimpleDoor: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-simple-door", "regular");
pub const HomeTable: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-table", "regular");
pub const HomeTemperatureIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-temperature-in", "regular");
pub const HomeTemperatureOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-temperature-out", "regular");
pub const HomeUser: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "home-user", "regular");
pub const HorizDistributionLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "horiz-distribution-left", "regular");
pub const HorizDistributionRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "horiz-distribution-right", "regular");
pub const HorizontalMerge: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "horizontal-merge", "regular");
pub const HorizontalSplit: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "horizontal-split", "regular");
pub const Hospital: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hospital", "regular");
pub const HospitalCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hospital-circle", "regular");
pub const HotAirBalloon: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hot-air-balloon", "regular");
pub const Hourglass: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hourglass", "regular");
pub const HouseRooms: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "house-rooms", "regular");
pub const Html5: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "html5", "regular");
pub const IceCream: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ice-cream", "regular");
pub const Iconoir: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "iconoir", "regular");
pub const Import: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "import", "regular");
pub const Inclination: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "inclination", "regular");
pub const Industry: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "industry", "regular");
pub const Infinite: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "infinite", "regular");
pub const InfoCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "info-circle", "regular");
pub const InputField: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "input-field", "regular");
pub const InputOutput: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "input-output", "regular");
pub const InputSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "input-search", "regular");
pub const Instagram: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "instagram", "regular");
pub const Internet: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "internet", "regular");
pub const Intersect: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "intersect", "regular");
pub const IntersectAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "intersect-alt", "regular");
pub const IosSettings: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ios-settings", "regular");
pub const IpAddressTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ip-address-tag", "regular");
pub const IrisScan: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "iris-scan", "regular");
pub const Italic: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "italic", "regular");
pub const ItalicSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "italic-square", "regular");
pub const Jellyfish: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "jellyfish", "regular");
pub const Journal: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "journal", "regular");
pub const JournalPage: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "journal-page", "regular");
pub const JpegFormat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "jpeg-format", "regular");
pub const JpgFormat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "jpg-format", "regular");
pub const KanbanBoard: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "kanban-board", "regular");
pub const Key: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "key", "regular");
pub const KeyBack: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "key-back", "regular");
pub const KeyCommand: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "key-command", "regular");
pub const KeyMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "key-minus", "regular");
pub const KeyPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "key-plus", "regular");
pub const KeyXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "key-xmark", "regular");
pub const Keyframe: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe", "regular");
pub const KeyframeAlignCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-align-center", "regular");
pub const KeyframeAlignHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-align-horizontal", "regular");
pub const KeyframeAlignVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-align-vertical", "regular");
pub const KeyframeMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-minus", "regular");
pub const KeyframeMinusIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-minus-in", "regular");
pub const KeyframePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-plus", "regular");
pub const KeyframePlusIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-plus-in", "regular");
pub const KeyframePosition: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-position", "regular");
pub const Keyframes: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframes", "regular");
pub const KeyframesCouple: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframes-couple", "regular");
pub const KeyframesMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframes-minus", "regular");
pub const KeyframesPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframes-plus", "regular");
pub const Label: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "label", "regular");
pub const Lamp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "lamp", "regular");
pub const Language: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "language", "regular");
pub const Laptop: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "laptop", "regular");
pub const LaptopCharging: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "laptop-charging", "regular");
pub const LaptopDevMode: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "laptop-dev-mode", "regular");
pub const LaptopFix: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "laptop-fix", "regular");
pub const LaptopWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "laptop-warning", "regular");
pub const LayoutLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "layout-left", "regular");
pub const LayoutRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "layout-right", "regular");
pub const Leaderboard: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "leaderboard", "regular");
pub const LeaderboardStar: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "leaderboard-star", "regular");
pub const Leaf: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "leaf", "regular");
pub const Learning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "learning", "regular");
pub const Lens: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "lens", "regular");
pub const LensPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "lens-plus", "regular");
pub const Lifebelt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "lifebelt", "regular");
pub const LightBulb: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "light-bulb", "regular");
pub const LightBulbOff: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "light-bulb-off", "regular");
pub const LightBulbOn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "light-bulb-on", "regular");
pub const LineSpace: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "line-space", "regular");
pub const Linear: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "linear", "regular");
pub const Link: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "link", "regular");
pub const LinkSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "link-slash", "regular");
pub const LinkXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "link-xmark", "regular");
pub const Linkedin: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "linkedin", "regular");
pub const Linux: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "linux", "regular");
pub const List: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "list", "regular");
pub const ListSelect: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "list-select", "regular");
pub const LitecoinCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "litecoin-circle", "regular");
pub const LitecoinRotateOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "litecoin-rotate-out", "regular");
pub const Lock: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "lock", "regular");
pub const LockSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "lock-slash", "regular");
pub const LockSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "lock-square", "regular");
pub const Loft3d: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "loft-3d", "regular");
pub const LogIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "log-in", "regular");
pub const LogNoAccess: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "log-no-access", "regular");
pub const LogOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "log-out", "regular");
pub const LongArrowDownLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-down-left", "regular");
pub const LongArrowDownRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-down-right", "regular");
pub const LongArrowLeftDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-left-down", "regular");
pub const LongArrowLeftUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-left-up", "regular");
pub const LongArrowRightDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-right-down", "regular");
pub const LongArrowRightUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-right-up", "regular");
pub const LongArrowUpLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-up-left", "regular");
pub const LongArrowUpRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-up-right", "regular");
pub const LotOfCash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "lot-of-cash", "regular");
pub const Lullaby: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "lullaby", "regular");
pub const MacControlKey: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mac-control-key", "regular");
pub const MacDock: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mac-dock", "regular");
pub const MacOptionKey: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mac-option-key", "regular");
pub const MacOsWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mac-os-window", "regular");
pub const MagicWand: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "magic-wand", "regular");
pub const Magnet: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "magnet", "regular");
pub const MagnetEnergy: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "magnet-energy", "regular");
pub const Mail: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mail", "regular");
pub const MailIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mail-in", "regular");
pub const MailOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mail-open", "regular");
pub const MailOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mail-out", "regular");
pub const Male: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "male", "regular");
pub const Map: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "map", "regular");
pub const MapPin: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "map-pin", "regular");
pub const MapPinMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "map-pin-minus", "regular");
pub const MapPinPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "map-pin-plus", "regular");
pub const MapPinXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "map-pin-xmark", "regular");
pub const MapXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "map-xmark", "regular");
pub const MapsArrow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "maps-arrow", "regular");
pub const MapsArrowDiagonal: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "maps-arrow-diagonal", "regular");
pub const MapsArrowXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "maps-arrow-xmark", "regular");
pub const MapsGoStraight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "maps-go-straight", "regular");
pub const MapsTurnBack: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "maps-turn-back", "regular");
pub const MapsTurnLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "maps-turn-left", "regular");
pub const MapsTurnRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "maps-turn-right", "regular");
pub const MaskSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mask-square", "regular");
pub const MastercardCard: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mastercard-card", "regular");
pub const Mastodon: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mastodon", "regular");
pub const MathBook: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "math-book", "regular");
pub const Maximize: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "maximize", "regular");
pub const Medal: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "medal", "regular");
pub const Medal1st: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "medal-1st", "regular");
pub const MediaImage: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "media-image", "regular");
pub const MediaImageFolder: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "media-image-folder", "regular");
pub const MediaImageList: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "media-image-list", "regular");
pub const MediaImagePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "media-image-plus", "regular");
pub const MediaImageXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "media-image-xmark", "regular");
pub const MediaVideo: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "media-video", "regular");
pub const MediaVideoFolder: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "media-video-folder", "regular");
pub const MediaVideoList: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "media-video-list", "regular");
pub const MediaVideoPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "media-video-plus", "regular");
pub const MediaVideoXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "media-video-xmark", "regular");
pub const Medium: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "medium", "regular");
pub const Megaphone: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "megaphone", "regular");
pub const Menu: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "menu", "regular");
pub const MenuScale: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "menu-scale", "regular");
pub const Message: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "message", "regular");
pub const MessageAlert: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "message-alert", "regular");
pub const MessageText: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "message-text", "regular");
pub const MeterArrowDownRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "meter-arrow-down-right", "regular");
pub const Metro: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "metro", "regular");
pub const Microphone: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone", "regular");
pub const MicrophoneCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone-check", "regular");
pub const MicrophoneMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone-minus", "regular");
pub const MicrophoneMute: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone-mute", "regular");
pub const MicrophonePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone-plus", "regular");
pub const MicrophoneSpeaking: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone-speaking", "regular");
pub const MicrophoneWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone-warning", "regular");
pub const Microscope: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microscope", "regular");
pub const Minus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "minus", "regular");
pub const MinusCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "minus-circle", "regular");
pub const MinusHexagon: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "minus-hexagon", "regular");
pub const MinusSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "minus-square", "regular");
pub const MinusSquareDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "minus-square-dashed", "regular");
pub const Mirror: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mirror", "regular");
pub const MobileDevMode: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mobile-dev-mode", "regular");
pub const MobileFingerprint: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mobile-fingerprint", "regular");
pub const MobileVoice: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mobile-voice", "regular");
pub const ModernTv: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "modern-tv", "regular");
pub const ModernTv4k: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "modern-tv-4k", "regular");
pub const MoneySquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "money-square", "regular");
pub const MoonSat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "moon-sat", "regular");
pub const MoreHoriz: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "more-horiz", "regular");
pub const MoreHorizCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "more-horiz-circle", "regular");
pub const MoreVert: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "more-vert", "regular");
pub const MoreVertCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "more-vert-circle", "regular");
pub const Motorcycle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "motorcycle", "regular");
pub const MouseButtonLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mouse-button-left", "regular");
pub const MouseButtonRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mouse-button-right", "regular");
pub const MouseScrollWheel: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mouse-scroll-wheel", "regular");
pub const Movie: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "movie", "regular");
pub const MpegFormat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mpeg-format", "regular");
pub const MultiBubble: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "multi-bubble", "regular");
pub const MultiMacOsWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "multi-mac-os-window", "regular");
pub const MultiWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "multi-window", "regular");
pub const MultiplePages: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "multiple-pages", "regular");
pub const MultiplePagesEmpty: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "multiple-pages-empty", "regular");
pub const MultiplePagesMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "multiple-pages-minus", "regular");
pub const MultiplePagesPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "multiple-pages-plus", "regular");
pub const MultiplePagesXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "multiple-pages-xmark", "regular");
pub const MusicDoubleNote: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "music-double-note", "regular");
pub const MusicDoubleNotePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "music-double-note-plus", "regular");
pub const MusicNote: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "music-note", "regular");
pub const MusicNotePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "music-note-plus", "regular");
pub const NSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "n-square", "regular");
pub const NavArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "nav-arrow-down", "regular");
pub const NavArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "nav-arrow-left", "regular");
pub const NavArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "nav-arrow-right", "regular");
pub const NavArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "nav-arrow-up", "regular");
pub const Navigator: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "navigator", "regular");
pub const NavigatorAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "navigator-alt", "regular");
pub const Neighbourhood: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "neighbourhood", "regular");
pub const Network: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "network", "regular");
pub const NetworkLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "network-left", "regular");
pub const NetworkReverse: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "network-reverse", "regular");
pub const NetworkRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "network-right", "regular");
pub const NewTab: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "new-tab", "regular");
pub const NintendoSwitch: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "nintendo-switch", "regular");
pub const NoSmokingCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "no-smoking-circle", "regular");
pub const NonBinary: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "non-binary", "regular");
pub const Notes: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "notes", "regular");
pub const Npm: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "npm", "regular");
pub const NpmSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "npm-square", "regular");
pub const Number0Square: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-0-square", "regular");
pub const Number1Square: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-1-square", "regular");
pub const Number2Square: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-2-square", "regular");
pub const Number3Square: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-3-square", "regular");
pub const Number4Square: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-4-square", "regular");
pub const Number5Square: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-5-square", "regular");
pub const Number6Square: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-6-square", "regular");
pub const Number7Square: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-7-square", "regular");
pub const Number8Square: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-8-square", "regular");
pub const Number9Square: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-9-square", "regular");
pub const NumberedListLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "numbered-list-left", "regular");
pub const NumberedListRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "numbered-list-right", "regular");
pub const OSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "o-square", "regular");
pub const Octagon: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "octagon", "regular");
pub const OffTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "off-tag", "regular");
pub const OilIndustry: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "oil-industry", "regular");
pub const Okrs: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "okrs", "regular");
pub const OnTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "on-tag", "regular");
pub const OneFingerSelectHandGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "one-finger-select-hand-gesture", "regular");
pub const OnePointCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "one-point-circle", "regular");
pub const OpenBook: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "open-book", "regular");
pub const OpenInBrowser: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "open-in-browser", "regular");
pub const OpenInWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "open-in-window", "regular");
pub const OpenNewWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "open-new-window", "regular");
pub const OpenSelectHandGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "open-select-hand-gesture", "regular");
pub const OpenVpn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "open-vpn", "regular");
pub const OrangeHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "orange-half", "regular");
pub const OrangeSlice: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "orange-slice", "regular");
pub const OrangeSliceAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "orange-slice-alt", "regular");
pub const OrganicFood: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "organic-food", "regular");
pub const OrganicFoodSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "organic-food-square", "regular");
pub const OrthogonalView: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "orthogonal-view", "regular");
pub const Package: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "package", "regular");
pub const PackageLock: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "package-lock", "regular");
pub const Packages: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "packages", "regular");
pub const Pacman: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pacman", "regular");
pub const Page: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page", "regular");
pub const PageDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-down", "regular");
pub const PageEdit: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-edit", "regular");
pub const PageFlip: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-flip", "regular");
pub const PageLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-left", "regular");
pub const PageMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-minus", "regular");
pub const PageMinusIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-minus-in", "regular");
pub const PagePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-plus", "regular");
pub const PagePlusIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-plus-in", "regular");
pub const PageRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-right", "regular");
pub const PageSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-search", "regular");
pub const PageStar: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-star", "regular");
pub const PageUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-up", "regular");
pub const Palette: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "palette", "regular");
pub const PanoramaEnlarge: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "panorama-enlarge", "regular");
pub const PanoramaReduce: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "panorama-reduce", "regular");
pub const Pants: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pants", "regular");
pub const PantsPockets: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pants-pockets", "regular");
pub const Parking: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "parking", "regular");
pub const PasswordCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "password-check", "regular");
pub const PasswordCursor: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "password-cursor", "regular");
pub const PasswordXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "password-xmark", "regular");
pub const PasteClipboard: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "paste-clipboard", "regular");
pub const PathArrow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "path-arrow", "regular");
pub const Pause: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pause", "regular");
pub const PauseWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pause-window", "regular");
pub const Paypal: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "paypal", "regular");
pub const PcCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pc-check", "regular");
pub const PcFirewall: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pc-firewall", "regular");
pub const PcMouse: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pc-mouse", "regular");
pub const PcNoEntry: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pc-no-entry", "regular");
pub const PcWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pc-warning", "regular");
pub const PeaceHand: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "peace-hand", "regular");
pub const Peerlist: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "peerlist", "regular");
pub const PenConnectBluetooth: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pen-connect-bluetooth", "regular");
pub const PenConnectWifi: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pen-connect-wifi", "regular");
pub const PenTablet: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pen-tablet", "regular");
pub const PenTabletConnectUsb: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pen-tablet-connect-usb", "regular");
pub const PenTabletConnectWifi: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pen-tablet-connect-wifi", "regular");
pub const Pentagon: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pentagon", "regular");
pub const PeopleTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "people-tag", "regular");
pub const PercentRotateOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "percent-rotate-out", "regular");
pub const Percentage: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "percentage", "regular");
pub const PercentageCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "percentage-circle", "regular");
pub const PercentageSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "percentage-square", "regular");
pub const PerspectiveView: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "perspective-view", "regular");
pub const PharmacyCrossCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pharmacy-cross-circle", "regular");
pub const PharmacyCrossTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pharmacy-cross-tag", "regular");
pub const Phone: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone", "regular");
pub const PhoneDisabled: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-disabled", "regular");
pub const PhoneIncome: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-income", "regular");
pub const PhoneMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-minus", "regular");
pub const PhoneOutcome: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-outcome", "regular");
pub const PhonePaused: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-paused", "regular");
pub const PhonePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-plus", "regular");
pub const PhoneXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-xmark", "regular");
pub const PiggyBank: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "piggy-bank", "regular");
pub const Pillow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pillow", "regular");
pub const Pin: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pin", "regular");
pub const PinSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pin-slash", "regular");
pub const PineTree: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pine-tree", "regular");
pub const Pinterest: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pinterest", "regular");
pub const Pipe3d: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pipe-3d", "regular");
pub const PizzaSlice: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pizza-slice", "regular");
pub const Planet: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "planet", "regular");
pub const PlanetAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "planet-alt", "regular");
pub const PlanetSat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "planet-sat", "regular");
pub const Planimetry: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "planimetry", "regular");
pub const Play: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "play", "regular");
pub const Playlist: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "playlist", "regular");
pub const PlaylistPlay: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "playlist-play", "regular");
pub const PlaylistPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "playlist-plus", "regular");
pub const PlaystationGamepad: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "playstation-gamepad", "regular");
pub const PlugTypeA: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "plug-type-a", "regular");
pub const PlugTypeC: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "plug-type-c", "regular");
pub const PlugTypeG: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "plug-type-g", "regular");
pub const PlugTypeL: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "plug-type-l", "regular");
pub const Plus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "plus", "regular");
pub const PlusCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "plus-circle", "regular");
pub const PlusSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "plus-square", "regular");
pub const PlusSquareDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "plus-square-dashed", "regular");
pub const PngFormat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "png-format", "regular");
pub const Pocket: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pocket", "regular");
pub const Podcast: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "podcast", "regular");
pub const Pokeball: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pokeball", "regular");
pub const PolarSh: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "polar-sh", "regular");
pub const Position: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "position", "regular");
pub const PositionAlign: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "position-align", "regular");
pub const Post: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "post", "regular");
pub const Potion: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "potion", "regular");
pub const Pound: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pound", "regular");
pub const PrecisionTool: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "precision-tool", "regular");
pub const Presentation: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "presentation", "regular");
pub const Printer: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "printer", "regular");
pub const PrintingPage: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "printing-page", "regular");
pub const PriorityDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "priority-down", "regular");
pub const PriorityHigh: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "priority-high", "regular");
pub const PriorityMedium: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "priority-medium", "regular");
pub const PriorityUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "priority-up", "regular");
pub const PrivacyPolicy: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "privacy-policy", "regular");
pub const PrivateWifi: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "private-wifi", "regular");
pub const ProfileCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "profile-circle", "regular");
pub const Prohibition: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "prohibition", "regular");
pub const ProjectCurve3d: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "project-curve-3d", "regular");
pub const Puzzle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "puzzle", "regular");
pub const QrCode: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "qr-code", "regular");
pub const QuestionMark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "question-mark", "regular");
pub const Quote: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "quote", "regular");
pub const QuoteMessage: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "quote-message", "regular");
pub const Radiation: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "radiation", "regular");
pub const Radius: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "radius", "regular");
pub const Rain: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rain", "regular");
pub const RawFormat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "raw-format", "regular");
pub const ReceiveDollars: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "receive-dollars", "regular");
pub const ReceiveEuros: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "receive-euros", "regular");
pub const ReceivePounds: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "receive-pounds", "regular");
pub const ReceiveYens: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "receive-yens", "regular");
pub const Redo: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "redo", "regular");
pub const RedoAction: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "redo-action", "regular");
pub const RedoCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "redo-circle", "regular");
pub const Reduce: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "reduce", "regular");
pub const Refresh: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "refresh", "regular");
pub const RefreshCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "refresh-circle", "regular");
pub const RefreshDouble: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "refresh-double", "regular");
pub const ReloadWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "reload-window", "regular");
pub const ReminderHandGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "reminder-hand-gesture", "regular");
pub const Repeat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "repeat", "regular");
pub const RepeatOnce: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "repeat-once", "regular");
pub const Reply: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "reply", "regular");
pub const ReplyToMessage: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "reply-to-message", "regular");
pub const ReportColumns: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "report-columns", "regular");
pub const Reports: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "reports", "regular");
pub const Repository: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "repository", "regular");
pub const Restart: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "restart", "regular");
pub const Rewind: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rewind", "regular");
pub const Rhombus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rhombus", "regular");
pub const RhombusArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rhombus-arrow-right", "regular");
pub const Rings: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rings", "regular");
pub const Rocket: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rocket", "regular");
pub const Rook: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rook", "regular");
pub const RotateCameraLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rotate-camera-left", "regular");
pub const RotateCameraRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rotate-camera-right", "regular");
pub const RoundFlask: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "round-flask", "regular");
pub const RoundedMirror: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rounded-mirror", "regular");
pub const RssFeed: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rss-feed", "regular");
pub const RssFeedTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rss-feed-tag", "regular");
pub const RubikCube: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rubik-cube", "regular");
pub const Ruler: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ruler", "regular");
pub const RulerArrows: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ruler-arrows", "regular");
pub const RulerCombine: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ruler-combine", "regular");
pub const RulerMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ruler-minus", "regular");
pub const RulerPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ruler-plus", "regular");
pub const Running: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "running", "regular");
pub const Safari: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "safari", "regular");
pub const Safe: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "safe", "regular");
pub const SafeArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "safe-arrow-left", "regular");
pub const SafeArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "safe-arrow-right", "regular");
pub const SafeOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "safe-open", "regular");
pub const Sandals: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sandals", "regular");
pub const ScaleFrameEnlarge: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "scale-frame-enlarge", "regular");
pub const ScaleFrameReduce: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "scale-frame-reduce", "regular");
pub const ScanBarcode: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "scan-barcode", "regular");
pub const ScanQrCode: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "scan-qr-code", "regular");
pub const Scanning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "scanning", "regular");
pub const Scarf: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "scarf", "regular");
pub const Scissor: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "scissor", "regular");
pub const ScissorAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "scissor-alt", "regular");
pub const Screenshot: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "screenshot", "regular");
pub const SeaAndSun: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sea-and-sun", "regular");
pub const SeaWaves: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sea-waves", "regular");
pub const Search: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "search", "regular");
pub const SearchEngine: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "search-engine", "regular");
pub const SearchWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "search-window", "regular");
pub const SecureWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "secure-window", "regular");
pub const SecurityPass: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "security-pass", "regular");
pub const SelectEdge3d: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "select-edge-3d", "regular");
pub const SelectFace3d: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "select-face-3d", "regular");
pub const SelectPoint3d: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "select-point-3d", "regular");
pub const SelectWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "select-window", "regular");
pub const SelectiveTool: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "selective-tool", "regular");
pub const Send: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "send", "regular");
pub const SendDiagonal: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "send-diagonal", "regular");
pub const SendDollars: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "send-dollars", "regular");
pub const SendEuros: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "send-euros", "regular");
pub const SendMail: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "send-mail", "regular");
pub const SendPounds: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "send-pounds", "regular");
pub const SendYens: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "send-yens", "regular");
pub const Server: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "server", "regular");
pub const ServerConnection: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "server-connection", "regular");
pub const Settings: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "settings", "regular");
pub const SettingsProfiles: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "settings-profiles", "regular");
pub const ShareAndroid: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "share-android", "regular");
pub const ShareIos: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "share-ios", "regular");
pub const Shield: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield", "regular");
pub const ShieldAlert: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-alert", "regular");
pub const ShieldAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-alt", "regular");
pub const ShieldBroken: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-broken", "regular");
pub const ShieldCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-check", "regular");
pub const ShieldDownload: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-download", "regular");
pub const ShieldEye: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-eye", "regular");
pub const ShieldLoading: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-loading", "regular");
pub const ShieldMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-minus", "regular");
pub const ShieldPlusIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-plus-in", "regular");
pub const ShieldQuestion: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-question", "regular");
pub const ShieldSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-search", "regular");
pub const ShieldUpload: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-upload", "regular");
pub const ShieldXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shield-xmark", "regular");
pub const Shirt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shirt", "regular");
pub const ShirtTankTop: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shirt-tank-top", "regular");
pub const Shop: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shop", "regular");
pub const ShopFourTiles: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shop-four-tiles", "regular");
pub const ShopFourTilesWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shop-four-tiles-window", "regular");
pub const ShopWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shop-window", "regular");
pub const ShoppingBag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shopping-bag", "regular");
pub const ShoppingBagArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shopping-bag-arrow-down", "regular");
pub const ShoppingBagArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shopping-bag-arrow-up", "regular");
pub const ShoppingBagCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shopping-bag-check", "regular");
pub const ShoppingBagMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shopping-bag-minus", "regular");
pub const ShoppingBagPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shopping-bag-plus", "regular");
pub const ShoppingBagPocket: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shopping-bag-pocket", "regular");
pub const ShoppingBagWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shopping-bag-warning", "regular");
pub const ShoppingCode: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shopping-code", "regular");
pub const ShoppingCodeCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shopping-code-check", "regular");
pub const ShoppingCodeXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shopping-code-xmark", "regular");
pub const ShortPants: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "short-pants", "regular");
pub const ShortPantsPockets: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "short-pants-pockets", "regular");
pub const ShortcutSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shortcut-square", "regular");
pub const Shuffle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shuffle", "regular");
pub const SidebarCollapse: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sidebar-collapse", "regular");
pub const SidebarExpand: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sidebar-expand", "regular");
pub const SigmaFunction: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sigma-function", "regular");
pub const SimpleCart: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "simple-cart", "regular");
pub const SineWave: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sine-wave", "regular");
pub const SingleTapGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "single-tap-gesture", "regular");
pub const Skateboard: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "skateboard", "regular");
pub const Skateboarding: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "skateboarding", "regular");
pub const SkipNext: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "skip-next", "regular");
pub const SkipPrev: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "skip-prev", "regular");
pub const Slash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "slash", "regular");
pub const SlashSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "slash-square", "regular");
pub const SleeperChair: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sleeper-chair", "regular");
pub const Slips: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "slips", "regular");
pub const SmallLamp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "small-lamp", "regular");
pub const SmallLampAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "small-lamp-alt", "regular");
pub const SmartphoneDevice: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "smartphone-device", "regular");
pub const Smoking: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "smoking", "regular");
pub const Snapchat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "snapchat", "regular");
pub const Snow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "snow", "regular");
pub const SnowFlake: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "snow-flake", "regular");
pub const Soap: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "soap", "regular");
pub const SoccerBall: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "soccer-ball", "regular");
pub const Sofa: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sofa", "regular");
pub const Soil: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "soil", "regular");
pub const SoilAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "soil-alt", "regular");
pub const Sort: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sort", "regular");
pub const SortDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sort-down", "regular");
pub const SortUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sort-up", "regular");
pub const SoundHigh: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sound-high", "regular");
pub const SoundLow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sound-low", "regular");
pub const SoundMin: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sound-min", "regular");
pub const SoundOff: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sound-off", "regular");
pub const Spades: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "spades", "regular");
pub const Spark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "spark", "regular");
pub const Sparks: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sparks", "regular");
pub const Sphere: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sphere", "regular");
pub const Spiral: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "spiral", "regular");
pub const SplitArea: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "split-area", "regular");
pub const SplitSquareDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "split-square-dashed", "regular");
pub const SpockHandGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "spock-hand-gesture", "regular");
pub const Spotify: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "spotify", "regular");
pub const Square: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "square", "regular");
pub const Square3dCornerToCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "square-3d-corner-to-corner", "regular");
pub const Square3dFromCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "square-3d-from-center", "regular");
pub const Square3dThreePoints: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "square-3d-three-points", "regular");
pub const SquareCursor: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "square-cursor", "regular");
pub const SquareDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "square-dashed", "regular");
pub const SquareWave: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "square-wave", "regular");
pub const Stackoverflow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "stackoverflow", "regular");
pub const Star: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "star", "regular");
pub const StarDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "star-dashed", "regular");
pub const StarHalfDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "star-half-dashed", "regular");
pub const StatDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "stat-down", "regular");
pub const StatUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "stat-up", "regular");
pub const StatsDownSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "stats-down-square", "regular");
pub const StatsReport: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "stats-report", "regular");
pub const StatsUpSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "stats-up-square", "regular");
pub const Strategy: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "strategy", "regular");
pub const Stretching: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "stretching", "regular");
pub const Strikethrough: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "strikethrough", "regular");
pub const Stroller: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "stroller", "regular");
pub const StyleBorder: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "style-border", "regular");
pub const SubmitDocument: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "submit-document", "regular");
pub const Substract: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "substract", "regular");
pub const Suggestion: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "suggestion", "regular");
pub const Suitcase: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "suitcase", "regular");
pub const SunLight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sun-light", "regular");
pub const SvgFormat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "svg-format", "regular");
pub const Sweep3d: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sweep-3d", "regular");
pub const Swimming: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "swimming", "regular");
pub const SwipeDownGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "swipe-down-gesture", "regular");
pub const SwipeLeftGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "swipe-left-gesture", "regular");
pub const SwipeRightGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "swipe-right-gesture", "regular");
pub const SwipeTwoFingersDownGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "swipe-two-fingers-down-gesture", "regular");
pub const SwipeTwoFingersLeftGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "swipe-two-fingers-left-gesture", "regular");
pub const SwipeTwoFingersRightGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "swipe-two-fingers-right-gesture", "regular");
pub const SwipeTwoFingersUpGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "swipe-two-fingers-up-gesture", "regular");
pub const SwipeUpGesture: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "swipe-up-gesture", "regular");
pub const SwitchOff: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "switch-off", "regular");
pub const SwitchOn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "switch-on", "regular");
pub const SystemRestart: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "system-restart", "regular");
pub const SystemShut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "system-shut", "regular");
pub const Table: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "table", "regular");
pub const Table2Columns: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "table-2-columns", "regular");
pub const TableRows: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "table-rows", "regular");
pub const TaskList: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "task-list", "regular");
pub const Telegram: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "telegram", "regular");
pub const TelegramCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "telegram-circle", "regular");
pub const TemperatureDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "temperature-down", "regular");
pub const TemperatureHigh: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "temperature-high", "regular");
pub const TemperatureLow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "temperature-low", "regular");
pub const TemperatureUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "temperature-up", "regular");
pub const TennisBall: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tennis-ball", "regular");
pub const TennisBallAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tennis-ball-alt", "regular");
pub const Terminal: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "terminal", "regular");
pub const TerminalTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "terminal-tag", "regular");
pub const TestTube: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "test-tube", "regular");
pub const Text: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "text", "regular");
pub const TextArrowsUpDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "text-arrows-up-down", "regular");
pub const TextBox: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "text-box", "regular");
pub const TextMagnifyingGlass: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "text-magnifying-glass", "regular");
pub const TextSize: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "text-size", "regular");
pub const TextSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "text-square", "regular");
pub const Threads: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "threads", "regular");
pub const ThreePointsCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "three-points-circle", "regular");
pub const ThreeStars: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "three-stars", "regular");
pub const ThumbsDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "thumbs-down", "regular");
pub const ThumbsUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "thumbs-up", "regular");
pub const Thunderstorm: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "thunderstorm", "regular");
pub const TifFormat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tif-format", "regular");
pub const TiffFormat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tiff-format", "regular");
pub const Tiktok: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tiktok", "regular");
pub const TimeZone: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "time-zone", "regular");
pub const Timer: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "timer", "regular");
pub const TimerOff: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "timer-off", "regular");
pub const Tools: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tools", "regular");
pub const Tournament: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tournament", "regular");
pub const Tower: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tower", "regular");
pub const TowerCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tower-check", "regular");
pub const TowerNoAccess: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tower-no-access", "regular");
pub const TowerWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tower-warning", "regular");
pub const Trademark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "trademark", "regular");
pub const Train: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "train", "regular");
pub const Tram: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tram", "regular");
pub const TransitionDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "transition-down", "regular");
pub const TransitionLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "transition-left", "regular");
pub const TransitionRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "transition-right", "regular");
pub const TransitionUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "transition-up", "regular");
pub const Translate: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "translate", "regular");
pub const Trash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "trash", "regular");
pub const Treadmill: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "treadmill", "regular");
pub const Tree: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tree", "regular");
pub const Trekking: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "trekking", "regular");
pub const Trello: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "trello", "regular");
pub const Triangle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "triangle", "regular");
pub const TriangleFlag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "triangle-flag", "regular");
pub const TriangleFlagCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "triangle-flag-circle", "regular");
pub const TriangleFlagTwoStripes: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "triangle-flag-two-stripes", "regular");
pub const Trophy: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "trophy", "regular");
pub const Truck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "truck", "regular");
pub const TruckGreen: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "truck-green", "regular");
pub const TruckLength: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "truck-length", "regular");
pub const Tunnel: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tunnel", "regular");
pub const Tv: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tv", "regular");
pub const TvFix: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tv-fix", "regular");
pub const TvWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tv-warning", "regular");
pub const Twitter: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "twitter", "regular");
pub const TwoPointsCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "two-points-circle", "regular");
pub const TwoSeaterSofa: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "two-seater-sofa", "regular");
pub const Type: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "type", "regular");
pub const UTurnArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "u-turn-arrow-left", "regular");
pub const UTurnArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "u-turn-arrow-right", "regular");
pub const Umbrella: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "umbrella", "regular");
pub const Underline: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "underline", "regular");
pub const UnderlineSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "underline-square", "regular");
pub const Undo: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "undo", "regular");
pub const UndoAction: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "undo-action", "regular");
pub const UndoCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "undo-circle", "regular");
pub const Union: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "union", "regular");
pub const UnionAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "union-alt", "regular");
pub const UnionHorizAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "union-horiz-alt", "regular");
pub const Unity: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "unity", "regular");
pub const Unity5: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "unity-5", "regular");
pub const Unjoin3d: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "unjoin-3d", "regular");
pub const Upload: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "upload", "regular");
pub const UploadDataWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "upload-data-window", "regular");
pub const UploadSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "upload-square", "regular");
pub const Usb: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "usb", "regular");
pub const User: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "user", "regular");
pub const UserBadgeCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "user-badge-check", "regular");
pub const UserBag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "user-bag", "regular");
pub const UserCart: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "user-cart", "regular");
pub const UserCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "user-circle", "regular");
pub const UserCrown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "user-crown", "regular");
pub const UserLove: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "user-love", "regular");
pub const UserPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "user-plus", "regular");
pub const UserScan: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "user-scan", "regular");
pub const UserSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "user-square", "regular");
pub const UserStar: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "user-star", "regular");
pub const UserXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "user-xmark", "regular");
pub const Vegan: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "vegan", "regular");
pub const VeganCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "vegan-circle", "regular");
pub const VeganSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "vegan-square", "regular");
pub const VehicleGreen: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "vehicle-green", "regular");
pub const VerticalMerge: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "vertical-merge", "regular");
pub const VerticalSplit: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "vertical-split", "regular");
pub const Vials: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "vials", "regular");
pub const VideoCamera: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "video-camera", "regular");
pub const VideoCameraOff: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "video-camera-off", "regular");
pub const VideoProjector: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "video-projector", "regular");
pub const View360: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "view-360", "regular");
pub const ViewColumns2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "view-columns-2", "regular");
pub const ViewColumns3: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "view-columns-3", "regular");
pub const ViewGrid: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "view-grid", "regular");
pub const ViewStructureDown: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "view-structure-down", "regular");
pub const ViewStructureUp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "view-structure-up", "regular");
pub const Voice: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "voice", "regular");
pub const VoiceCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "voice-check", "regular");
pub const VoiceCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "voice-circle", "regular");
pub const VoiceLockCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "voice-lock-circle", "regular");
pub const VoiceScan: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "voice-scan", "regular");
pub const VoiceSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "voice-square", "regular");
pub const VoiceXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "voice-xmark", "regular");
pub const VrTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "vr-tag", "regular");
pub const VueJs: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "vue-js", "regular");
pub const Waist: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "waist", "regular");
pub const Walking: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "walking", "regular");
pub const Wallet: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wallet", "regular");
pub const WarningCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "warning-circle", "regular");
pub const WarningHexagon: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "warning-hexagon", "regular");
pub const WarningSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "warning-square", "regular");
pub const WarningTriangle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "warning-triangle", "regular");
pub const WarningWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "warning-window", "regular");
pub const Wash: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wash", "regular");
pub const WashingMachine: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "washing-machine", "regular");
pub const WateringSoil: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "watering-soil", "regular");
pub const WebWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "web-window", "regular");
pub const WebWindowEnergyConsumption: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "web-window-energy-consumption", "regular");
pub const WebWindowXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "web-window-xmark", "regular");
pub const WebpFormat: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "webp-format", "regular");
pub const Weight: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "weight", "regular");
pub const WeightAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "weight-alt", "regular");
pub const Whatsapp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "whatsapp", "regular");
pub const WhiteFlag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "white-flag", "regular");
pub const Wifi: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wifi", "regular");
pub const WifiOff: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wifi-off", "regular");
pub const WifiSignalNone: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wifi-signal-none", "regular");
pub const WifiTag: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wifi-tag", "regular");
pub const WifiWarning: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wifi-warning", "regular");
pub const WifiXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wifi-xmark", "regular");
pub const Wind: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wind", "regular");
pub const WindowCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "window-check", "regular");
pub const WindowLock: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "window-lock", "regular");
pub const WindowNoAccess: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "window-no-access", "regular");
pub const WindowTabs: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "window-tabs", "regular");
pub const WindowXmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "window-xmark", "regular");
pub const Windows: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "windows", "regular");
pub const Wolf: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wolf", "regular");
pub const WrapText: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wrap-text", "regular");
pub const Wrench: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wrench", "regular");
pub const Wristwatch: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wristwatch", "regular");
pub const Www: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "www", "regular");
pub const X: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "x", "regular");
pub const XSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "x-square", "regular");
pub const XboxA: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "xbox-a", "regular");
pub const XboxB: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "xbox-b", "regular");
pub const XboxX: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "xbox-x", "regular");
pub const XboxY: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "xbox-y", "regular");
pub const Xmark: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "xmark", "regular");
pub const XmarkCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "xmark-circle", "regular");
pub const XmarkSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "xmark-square", "regular");
pub const XrayView: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "xray-view", "regular");
pub const YSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "y-square", "regular");
pub const Yelp: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "yelp", "regular");
pub const Yen: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "yen", "regular");
pub const YenSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "yen-square", "regular");
pub const Yoga: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "yoga", "regular");
pub const Youtube: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "youtube", "regular");
pub const ZSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "z-square", "regular");
pub const ZoomIn: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "zoom-in", "regular");
pub const ZoomOut: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "zoom-out", "regular");
pub const AdobeAfterEffects2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "adobe-after-effects", "solid");
pub const AdobeIllustrator2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "adobe-illustrator", "solid");
pub const AdobeIndesign2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "adobe-indesign", "solid");
pub const AdobeLightroom2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "adobe-lightroom", "solid");
pub const AdobePhotoshop2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "adobe-photoshop", "solid");
pub const AdobeXd2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "adobe-xd", "solid");
pub const Airplay2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "airplay", "solid");
pub const Alarm2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "alarm", "solid");
pub const AlignBottomBox2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-bottom-box", "solid");
pub const AlignHorizontalCenters2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-horizontal-centers", "solid");
pub const AlignHorizontalSpacing2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-horizontal-spacing", "solid");
pub const AlignLeftBox2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-left-box", "solid");
pub const AlignRightBox2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-right-box", "solid");
pub const AlignTopBox2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-top-box", "solid");
pub const AlignVerticalCenters2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-vertical-centers", "solid");
pub const AlignVerticalSpacing2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "align-vertical-spacing", "solid");
pub const AppNotification2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "app-notification", "solid");
pub const AppStore2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "app-store", "solid");
pub const AppleShortcuts2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "apple-shortcuts", "solid");
pub const ArrowDownCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-circle", "solid");
pub const ArrowDownLeftCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-left-circle", "solid");
pub const ArrowDownLeftSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-left-square", "solid");
pub const ArrowDownRightCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-right-circle", "solid");
pub const ArrowDownRightSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-down-right-square", "solid");
pub const ArrowLeftCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-left-circle", "solid");
pub const ArrowLeftTag2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-left-tag", "solid");
pub const ArrowRightCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-right-circle", "solid");
pub const ArrowRightTag2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-right-tag", "solid");
pub const ArrowUpCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-circle", "solid");
pub const ArrowUpLeftCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-left-circle", "solid");
pub const ArrowUpLeftSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-left-square", "solid");
pub const ArrowUpRightCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-right-circle", "solid");
pub const ArrowUpRightSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "arrow-up-right-square", "solid");
pub const Bathroom2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bathroom", "solid");
pub const BellNotification2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bell-notification", "solid");
pub const BitcoinCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bitcoin-circle", "solid");
pub const BluetoothTag2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bluetooth-tag", "solid");
pub const BoldSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bold-square", "solid");
pub const Book2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "book", "solid");
pub const Bookmark2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bookmark", "solid");
pub const BookmarkCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bookmark-circle", "solid");
pub const BubbleSearch2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bubble-search", "solid");
pub const BubbleXmark2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bubble-xmark", "solid");
pub const Bug2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "bug", "solid");
pub const CableTag2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cable-tag", "solid");
pub const CalendarArrowDown2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-arrow-down", "solid");
pub const CalendarArrowUp2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-arrow-up", "solid");
pub const CalendarCheck2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-check", "solid");
pub const CalendarMinus2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-minus", "solid");
pub const CalendarPlus2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-plus", "solid");
pub const CalendarRotate2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-rotate", "solid");
pub const CalendarXmark2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "calendar-xmark", "solid");
pub const Camera2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "camera", "solid");
pub const Cash2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cash", "solid");
pub const CenterAlign2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "center-align", "solid");
pub const ChatBubble2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble", "solid");
pub const ChatBubbleCheck2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble-check", "solid");
pub const ChatBubbleEmpty2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble-empty", "solid");
pub const ChatBubbleQuestion2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble-question", "solid");
pub const ChatBubbleTranslate2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble-translate", "solid");
pub const ChatBubbleWarning2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble-warning", "solid");
pub const ChatBubbleXmark2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-bubble-xmark", "solid");
pub const ChatLines2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-lines", "solid");
pub const ChatMinusIn2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-minus-in", "solid");
pub const ChatPlusIn2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "chat-plus-in", "solid");
pub const CheckCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "check-circle", "solid");
pub const CheckSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "check-square", "solid");
pub const Clock2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "clock", "solid");
pub const ClosedCaptionsTag2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "closed-captions-tag", "solid");
pub const CloudSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cloud-square", "solid");
pub const CompAlignBottom2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "comp-align-bottom", "solid");
pub const CompAlignLeft2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "comp-align-left", "solid");
pub const CompAlignRight2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "comp-align-right", "solid");
pub const CompAlignTop2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "comp-align-top", "solid");
pub const Compass2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "compass", "solid");
pub const Component2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "component", "solid");
pub const CoolingSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cooling-square", "solid");
pub const CreditCard2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "credit-card", "solid");
pub const CubeDots2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cube-dots", "solid");
pub const CubeScan2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "cube-scan", "solid");
pub const Database2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database", "solid");
pub const DatabaseCheck2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-check", "solid");
pub const DatabaseTag2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-tag", "solid");
pub const DatabaseXmark2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "database-xmark", "solid");
pub const DesignNib2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "design-nib", "solid");
pub const Diameter2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "diameter", "solid");
pub const Divide2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "divide", "solid");
pub const DivideThree2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "divide-three", "solid");
pub const DogecoinCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dogecoin-circle", "solid");
pub const DollarCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dollar-circle", "solid");
pub const DotsGrid3x32: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "dots-grid-3x3", "solid");
pub const DownloadCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "download-circle", "solid");
pub const DownloadSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "download-square", "solid");
pub const Drag2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "drag", "solid");
pub const Droplet2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "droplet", "solid");
pub const DropletSnowFlakeIn2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "droplet-snow-flake-in", "solid");
pub const Erase2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "erase", "solid");
pub const EthereumCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ethereum-circle", "solid");
pub const EuroSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "euro-square", "solid");
pub const Eye2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "eye", "solid");
pub const Facetime2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "facetime", "solid");
pub const FastArrowDownSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-arrow-down-square", "solid");
pub const FastArrowLeftSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-arrow-left-square", "solid");
pub const FastArrowRightSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-arrow-right-square", "solid");
pub const FastArrowUpSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fast-arrow-up-square", "solid");
pub const FillColor2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fill-color", "solid");
pub const Filter2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "filter", "solid");
pub const FilterListCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "filter-list-circle", "solid");
pub const Flash2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "flash", "solid");
pub const Flask2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "flask", "solid");
pub const Forward2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "forward", "solid");
pub const FrameTool2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "frame-tool", "solid");
pub const FxTag2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "fx-tag", "solid");
pub const Git2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "git", "solid");
pub const GoogleCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "google-circle", "solid");
pub const GraduationCap2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "graduation-cap", "solid");
pub const HdDisplay2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hd-display", "solid");
pub const Headset2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "headset", "solid");
pub const HeadsetBolt2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "headset-bolt", "solid");
pub const HeadsetWarning2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "headset-warning", "solid");
pub const Heart2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "heart", "solid");
pub const HeatingSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "heating-square", "solid");
pub const HelpCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "help-circle", "solid");
pub const HelpSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "help-square", "solid");
pub const HorizDistributionLeft2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "horiz-distribution-left", "solid");
pub const HorizDistributionRight2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "horiz-distribution-right", "solid");
pub const HospitalCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "hospital-circle", "solid");
pub const IceCream2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "ice-cream", "solid");
pub const InfoCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "info-circle", "solid");
pub const ItalicSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "italic-square", "solid");
pub const Keyframe2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe", "solid");
pub const KeyframeAlignCenter2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-align-center", "solid");
pub const KeyframeAlignHorizontal2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-align-horizontal", "solid");
pub const KeyframeAlignVertical2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-align-vertical", "solid");
pub const KeyframeMinus2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-minus", "solid");
pub const KeyframeMinusIn2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-minus-in", "solid");
pub const KeyframePlus2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-plus", "solid");
pub const KeyframePlusIn2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-plus-in", "solid");
pub const KeyframePosition2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframe-position", "solid");
pub const Keyframes2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframes", "solid");
pub const KeyframesCouple2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "keyframes-couple", "solid");
pub const Label2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "label", "solid");
pub const LitecoinCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "litecoin-circle", "solid");
pub const LongArrowDownLeft2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-down-left", "solid");
pub const LongArrowDownRight2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-down-right", "solid");
pub const LongArrowLeftDown2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-left-down", "solid");
pub const LongArrowLeftUp2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-left-up", "solid");
pub const LongArrowRightDown2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-right-down", "solid");
pub const LongArrowRightUp2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-right-up", "solid");
pub const LongArrowUpLeft2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-up-left", "solid");
pub const LongArrowUpRight2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "long-arrow-up-right", "solid");
pub const Magnet2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "magnet", "solid");
pub const Mail2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mail", "solid");
pub const MailIn2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mail-in", "solid");
pub const MailOpen2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mail-open", "solid");
pub const MailOut2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "mail-out", "solid");
pub const Medal2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "medal", "solid");
pub const Medal1st2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "medal-1st", "solid");
pub const Message2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "message", "solid");
pub const MessageAlert2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "message-alert", "solid");
pub const MessageText2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "message-text", "solid");
pub const Microphone2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone", "solid");
pub const MicrophoneCheck2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone-check", "solid");
pub const MicrophoneMinus2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone-minus", "solid");
pub const MicrophoneMute2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone-mute", "solid");
pub const MicrophonePlus2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone-plus", "solid");
pub const MicrophoneSpeaking2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone-speaking", "solid");
pub const MicrophoneWarning2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microphone-warning", "solid");
pub const Microscope2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "microscope", "solid");
pub const MinusCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "minus-circle", "solid");
pub const MinusSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "minus-square", "solid");
pub const MoneySquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "money-square", "solid");
pub const MultiBubble2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "multi-bubble", "solid");
pub const MusicNote2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "music-note", "solid");
pub const MusicNotePlus2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "music-note-plus", "solid");
pub const NavArrowDown2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "nav-arrow-down", "solid");
pub const NavArrowLeft2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "nav-arrow-left", "solid");
pub const NavArrowRight2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "nav-arrow-right", "solid");
pub const NavArrowUp2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "nav-arrow-up", "solid");
pub const Network2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "network", "solid");
pub const NetworkLeft2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "network-left", "solid");
pub const NetworkReverse2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "network-reverse", "solid");
pub const NetworkRight2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "network-right", "solid");
pub const Number0Square2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-0-square", "solid");
pub const Number1Square2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-1-square", "solid");
pub const Number2Square2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-2-square", "solid");
pub const Number3Square2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-3-square", "solid");
pub const Number4Square2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-4-square", "solid");
pub const Number5Square2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-5-square", "solid");
pub const Number6Square2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-6-square", "solid");
pub const Number7Square2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-7-square", "solid");
pub const Number8Square2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-8-square", "solid");
pub const Number9Square2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "number-9-square", "solid");
pub const PageDown2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-down", "solid");
pub const PageLeft2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-left", "solid");
pub const PageRight2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-right", "solid");
pub const PageUp2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "page-up", "solid");
pub const PathArrow2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "path-arrow", "solid");
pub const Pause2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pause", "solid");
pub const Peerlist2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "peerlist", "solid");
pub const PercentageCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "percentage-circle", "solid");
pub const PercentageSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "percentage-square", "solid");
pub const Phone2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone", "solid");
pub const PhoneIncome2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-income", "solid");
pub const PhoneMinus2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-minus", "solid");
pub const PhoneOutcome2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-outcome", "solid");
pub const PhonePaused2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-paused", "solid");
pub const PhonePlus2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-plus", "solid");
pub const PhoneXmark2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "phone-xmark", "solid");
pub const Pin2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pin", "solid");
pub const PinSlash2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pin-slash", "solid");
pub const Planet2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "planet", "solid");
pub const Play2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "play", "solid");
pub const PlusCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "plus-circle", "solid");
pub const PlusSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "plus-square", "solid");
pub const Pocket2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "pocket", "solid");
pub const Podcast2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "podcast", "solid");
pub const Post2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "post", "solid");
pub const Presentation2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "presentation", "solid");
pub const PriorityDown2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "priority-down", "solid");
pub const PriorityHigh2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "priority-high", "solid");
pub const PriorityMedium2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "priority-medium", "solid");
pub const PriorityUp2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "priority-up", "solid");
pub const Quote2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "quote", "solid");
pub const QuoteMessage2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "quote-message", "solid");
pub const Radiation2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "radiation", "solid");
pub const Radius2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "radius", "solid");
pub const RedoCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "redo-circle", "solid");
pub const RefreshCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "refresh-circle", "solid");
pub const Reports2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "reports", "solid");
pub const Rewind2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rewind", "solid");
pub const RhombusArrowRight2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rhombus-arrow-right", "solid");
pub const RoundFlask2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "round-flask", "solid");
pub const RssFeedTag2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "rss-feed-tag", "solid");
pub const Send2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "send", "solid");
pub const SendDiagonal2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "send-diagonal", "solid");
pub const SendMail2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "send-mail", "solid");
pub const Server2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "server", "solid");
pub const ServerConnection2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "server-connection", "solid");
pub const ShareAndroid2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "share-android", "solid");
pub const ShortcutSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "shortcut-square", "solid");
pub const SkipNext2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "skip-next", "solid");
pub const SkipPrev2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "skip-prev", "solid");
pub const Snapchat2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "snapchat", "solid");
pub const SoundHigh2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sound-high", "solid");
pub const SoundLow2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sound-low", "solid");
pub const SoundMin2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sound-min", "solid");
pub const SoundOff2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sound-off", "solid");
pub const Spark2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "spark", "solid");
pub const Sparks2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "sparks", "solid");
pub const SquareCursor2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "square-cursor", "solid");
pub const Star2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "star", "solid");
pub const StatsDownSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "stats-down-square", "solid");
pub const StatsUpSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "stats-up-square", "solid");
pub const StyleBorder2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "style-border", "solid");
pub const TestTube2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "test-tube", "solid");
pub const TextSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "text-square", "solid");
pub const ThreeStars2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "three-stars", "solid");
pub const Tiktok2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "tiktok", "solid");
pub const Timer2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "timer", "solid");
pub const TransitionDown2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "transition-down", "solid");
pub const TransitionLeft2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "transition-left", "solid");
pub const TransitionRight2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "transition-right", "solid");
pub const TransitionUp2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "transition-up", "solid");
pub const Trash2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "trash", "solid");
pub const UnderlineSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "underline-square", "solid");
pub const UndoCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "undo-circle", "solid");
pub const UploadSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "upload-square", "solid");
pub const Usb2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "usb", "solid");
pub const Vials2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "vials", "solid");
pub const Wallet2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wallet", "solid");
pub const WarningCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "warning-circle", "solid");
pub const WarningSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "warning-square", "solid");
pub const WarningTriangle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "warning-triangle", "solid");
pub const WebWindow2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "web-window", "solid");
pub const WebWindowEnergyConsumption2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "web-window-energy-consumption", "solid");
pub const WebWindowXmark2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "web-window-xmark", "solid");
pub const Whatsapp2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "whatsapp", "solid");
pub const WhiteFlag2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "white-flag", "solid");
pub const WifiSignalNone2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wifi-signal-none", "solid");
pub const WifiTag2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wifi-tag", "solid");
pub const WifiWarning2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wifi-warning", "solid");
pub const WindowTabs2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "window-tabs", "solid");
pub const Wolf2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "wolf", "solid");
pub const XmarkCircle2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "xmark-circle", "solid");
pub const XmarkSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "xmark-square", "solid");
pub const YenSquare2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "yen-square", "solid");
pub const Youtube2: super::PackIcon = super::PackIcon::new(super::IconPack::Iconoir, "youtube", "solid");
