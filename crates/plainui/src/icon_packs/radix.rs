// radix icons (pinned upstream: https://github.com/radix-ui/icons, license: MIT).

pub const BLOB: &[u8] = include_bytes!("../../assets/icons/radix.blob");

/// (key `<style>/<name>`, byte offset, byte length), sorted by key.
pub const INDEX: &[(&str, u32, u32)] = &[
    ("regular/accessibility", 0, 1639),
    ("regular/activity-log", 1639, 1148),
    ("regular/align-baseline", 2787, 1417),
    ("regular/align-bottom", 4204, 320),
    ("regular/align-center", 4524, 639),
    ("regular/align-center-horizontally", 5163, 677),
    ("regular/align-center-vertically", 5840, 590),
    ("regular/align-end", 6430, 567),
    ("regular/align-horizontal-centers", 6997, 728),
    ("regular/align-left", 7725, 570),
    ("regular/align-right", 8295, 434),
    ("regular/align-start", 8729, 622),
    ("regular/align-stretch", 9351, 832),
    ("regular/align-top", 10183, 395),
    ("regular/align-vertical-centers", 10578, 651),
    ("regular/all-sides", 11229, 259),
    ("regular/angle", 11488, 1369),
    ("regular/archive", 12857, 641),
    ("regular/arrow-bottom-left", 13498, 572),
    ("regular/arrow-bottom-right", 14070, 569),
    ("regular/arrow-down", 14639, 592),
    ("regular/arrow-left", 15231, 608),
    ("regular/arrow-right", 15839, 566),
    ("regular/arrow-top-left", 16405, 585),
    ("regular/arrow-top-right", 16990, 582),
    ("regular/arrow-up", 17572, 612),
    ("regular/aspect-ratio", 18184, 1113),
    ("regular/avatar", 19297, 1261),
    ("regular/backpack", 20558, 881),
    ("regular/badge", 21439, 600),
    ("regular/bar-chart", 22039, 1022),
    ("regular/bell", 23061, 1109),
    ("regular/blending-mode", 24170, 444),
    ("regular/bookmark", 24614, 552),
    ("regular/bookmark-filled", 25166, 458),
    ("regular/border-all", 25624, 982),
    ("regular/border-bottom", 26606, 1990),
    ("regular/border-dashed", 28596, 528),
    ("regular/border-dotted", 29124, 797),
    ("regular/border-left", 29921, 2727),
    ("regular/border-none", 32648, 2497),
    ("regular/border-right", 35145, 2515),
    ("regular/border-solid", 37660, 333),
    ("regular/border-split", 37993, 1443),
    ("regular/border-style", 39436, 1487),
    ("regular/border-top", 40923, 2784),
    ("regular/border-width", 43707, 190),
    ("regular/box", 43897, 546),
    ("regular/box-model", 44443, 481),
    ("regular/button", 44924, 1003),
    ("regular/calendar", 45927, 2224),
    ("regular/camera", 48151, 1048),
    ("regular/card-stack", 49199, 565),
    ("regular/card-stack-minus", 49764, 689),
    ("regular/card-stack-plus", 50453, 809),
    ("regular/caret-down", 51262, 532),
    ("regular/caret-left", 51794, 530),
    ("regular/caret-right", 52324, 532),
    ("regular/caret-sort", 52856, 901),
    ("regular/caret-up", 53757, 532),
    ("regular/chat-bubble", 54289, 757),
    ("regular/check", 55046, 531),
    ("regular/check-circled", 55577, 978),
    ("regular/checkbox", 56555, 801),
    ("regular/chevron-down", 57356, 483),
    ("regular/chevron-left", 57839, 512),
    ("regular/chevron-right", 58351, 484),
    ("regular/chevron-up", 58835, 483),
    ("regular/circle", 59318, 554),
    ("regular/circle-backslash", 59872, 699),
    ("regular/clipboard", 60571, 577),
    ("regular/clipboard-copy", 61148, 1986),
    ("regular/clock", 63134, 890),
    ("regular/code", 64024, 1089),
    ("regular/codesandbox-logo", 65113, 1083),
    ("regular/color-wheel", 66196, 1055),
    ("regular/column-spacing", 67251, 1296),
    ("regular/columns", 68547, 264),
    ("regular/commit", 68811, 775),
    ("regular/component-1", 69586, 1663),
    ("regular/component-2", 71249, 2224),
    ("regular/component-boolean", 73473, 487),
    ("regular/component-instance", 73960, 514),
    ("regular/component-none", 74474, 875),
    ("regular/component-placeholder", 75349, 3461),
    ("regular/container", 78810, 2065),
    ("regular/cookie", 80875, 3542),
    ("regular/copy", 84417, 754),
    ("regular/corner-bottom-left", 85171, 723),
    ("regular/corner-bottom-right", 85894, 725),
    ("regular/corner-top-left", 86619, 719),
    ("regular/corner-top-right", 87338, 721),
    ("regular/corners", 88059, 2482),
    ("regular/countdown-timer", 90541, 1049),
    ("regular/counter-clockwise-clock", 91590, 1318),
    ("regular/crop", 92908, 647),
    ("regular/cross-1", 93555, 752),
    ("regular/cross-2", 94307, 725),
    ("regular/cross-circled", 95032, 1142),
    ("regular/crosshair-1", 96174, 999),
    ("regular/crosshair-2", 97173, 1003),
    ("regular/crumpled-paper", 98176, 1898),
    ("regular/cube", 100074, 694),
    ("regular/cursor-arrow", 100768, 963),
    ("regular/cursor-text", 101731, 1129),
    ("regular/dash", 102860, 309),
    ("regular/dashboard", 103169, 5027),
    ("regular/database", 108196, 2946),
    ("regular/desktop", 111142, 706),
    ("regular/dimensions", 111848, 1519),
    ("regular/disc", 113367, 1030),
    ("regular/discord-logo", 114397, 4859),
    ("regular/divider-horizontal", 119256, 258),
    ("regular/divider-vertical", 119514, 257),
    ("regular/dot", 119771, 465),
    ("regular/dot-filled", 120236, 296),
    ("regular/dot-solid", 120532, 312),
    ("regular/dots-horizontal", 120844, 631),
    ("regular/dots-vertical", 121475, 631),
    ("regular/double-arrow-down", 122106, 895),
    ("regular/double-arrow-left", 123001, 901),
    ("regular/double-arrow-right", 123902, 895),
    ("regular/double-arrow-up", 124797, 901),
    ("regular/download", 125698, 928),
    ("regular/drag-handle-dots-1", 126626, 1467),
    ("regular/drag-handle-dots-2", 128093, 1138),
    ("regular/drag-handle-horizontal", 129231, 1136),
    ("regular/drag-handle-vertical", 130367, 1173),
    ("regular/drawing-pin", 131540, 896),
    ("regular/drawing-pin-filled", 132436, 1525),
    ("regular/drawing-pin-solid", 133961, 1747),
    ("regular/dropdown-menu", 135708, 1368),
    ("regular/enter", 137076, 749),
    ("regular/enter-full-screen", 137825, 820),
    ("regular/envelope-closed", 138645, 547),
    ("regular/envelope-open", 139192, 655),
    ("regular/eraser", 139847, 698),
    ("regular/exclamation-circled", 140545, 997),
    ("regular/exclamation-mark", 141542, 578),
    ("regular/exclamation-triangle", 142120, 1019),
    ("regular/exit", 143139, 958),
    ("regular/exit-full-screen", 144097, 766),
    ("regular/external-link", 144863, 1226),
    ("regular/eye-closed", 146089, 1500),
    ("regular/eye-none", 147589, 1156),
    ("regular/eye-open", 148745, 767),
    ("regular/face", 149512, 1425),
    ("regular/figma-logo", 150937, 1656),
    ("regular/file", 152593, 528),
    ("regular/file-minus", 153121, 637),
    ("regular/file-plus", 153758, 784),
    ("regular/file-text", 154542, 974),
    ("regular/filter", 155516, 618),
    ("regular/font-bold", 156134, 775),
    ("regular/font-family", 156909, 1043),
    ("regular/font-italic", 157952, 614),
    ("regular/font-roman", 158566, 595),
    ("regular/font-size", 159161, 1465),
    ("regular/font-style", 160626, 1735),
    ("regular/frame", 162361, 799),
    ("regular/framer-logo", 163160, 878),
    ("regular/gear", 164038, 2808),
    ("regular/github-logo", 166846, 1297),
    ("regular/globe", 168143, 2860),
    ("regular/globe-2", 171003, 1066),
    ("regular/grid", 172069, 587),
    ("regular/group", 172656, 2129),
    ("regular/half-1", 174785, 587),
    ("regular/half-2", 175372, 492),
    ("regular/hamburger-menu", 175864, 673),
    ("regular/hand", 176537, 4392),
    ("regular/heading", 180929, 1193),
    ("regular/heart", 182122, 1276),
    ("regular/heart-filled", 183398, 673),
    ("regular/height", 184071, 895),
    ("regular/hobby-knife", 184966, 841),
    ("regular/home", 185807, 916),
    ("regular/iconjar-logo", 186723, 1987),
    ("regular/id-card", 188710, 1108),
    ("regular/image", 189818, 1313),
    ("regular/info-circled", 191131, 914),
    ("regular/inner-shadow", 192045, 3168),
    ("regular/input", 195213, 1294),
    ("regular/instagram-logo", 196507, 2849),
    ("regular/justify-center", 199356, 842),
    ("regular/justify-end", 200198, 728),
    ("regular/justify-start", 200926, 726),
    ("regular/justify-stretch", 201652, 880),
    ("regular/keyboard", 202532, 765),
    ("regular/lap-timer", 203297, 1153),
    ("regular/laptop", 204450, 370),
    ("regular/layers", 204820, 1347),
    ("regular/layout", 206167, 578),
    ("regular/letter-case-capitalize", 206745, 1267),
    ("regular/letter-case-lowercase", 208012, 1411),
    ("regular/letter-case-toggle", 209423, 1269),
    ("regular/letter-case-uppercase", 210692, 1296),
    ("regular/letter-spacing", 211988, 1850),
    ("regular/lightning-bolt", 213838, 913),
    ("regular/line-height", 214751, 1615),
    ("regular/link-1", 216366, 2165),
    ("regular/link-2", 218531, 2374),
    ("regular/link-break-1", 220905, 1802),
    ("regular/link-break-2", 222707, 3574),
    ("regular/link-none-1", 226281, 1967),
    ("regular/link-none-2", 228248, 2134),
    ("regular/linkedin-logo", 230382, 833),
    ("regular/list-bullet", 231215, 1256),
    ("regular/lock-closed", 232471, 774),
    ("regular/lock-open-1", 233245, 671),
    ("regular/lock-open-2", 233916, 773),
    ("regular/loop", 234689, 1250),
    ("regular/magic-wand", 235939, 2170),
    ("regular/magnifying-glass", 238109, 555),
    ("regular/margin", 238664, 3770),
    ("regular/mask-off", 242434, 753),
    ("regular/mask-on", 243187, 434),
    ("regular/minimize", 243621, 1019),
    ("regular/minus", 244640, 281),
    ("regular/minus-circled", 244921, 767),
    ("regular/mix", 245688, 1722),
    ("regular/mixer-horizontal", 247410, 1258),
    ("regular/mixer-vertical", 248668, 1191),
    ("regular/mobile", 249859, 627),
    ("regular/modulz-logo", 250486, 711),
    ("regular/moon", 251197, 3591),
    ("regular/move", 254788, 2082),
    ("regular/notion-logo", 256870, 1581),
    ("regular/opacity", 258451, 384),
    ("regular/open-in-new-window", 258835, 866),
    ("regular/outer-shadow", 259701, 2425),
    ("regular/overline", 262126, 818),
    ("regular/padding", 262944, 1699),
    ("regular/panel-bottom", 264643, 4845),
    ("regular/panel-bottom-minimized", 269488, 5336),
    ("regular/panel-left", 274824, 4828),
    ("regular/panel-left-minimized", 279652, 5314),
    ("regular/panel-right", 284966, 4854),
    ("regular/panel-right-minimized", 289820, 5350),
    ("regular/paper-plane", 295170, 712),
    ("regular/pause", 295882, 583),
    ("regular/pencil-1", 296465, 689),
    ("regular/pencil-2", 297154, 2276),
    ("regular/people", 299430, 1923),
    ("regular/person", 301353, 1093),
    ("regular/pie-chart", 302446, 718),
    ("regular/pilcrow", 303164, 585),
    ("regular/pin-bottom", 303749, 865),
    ("regular/pin-left", 304614, 873),
    ("regular/pin-right", 305487, 879),
    ("regular/pin-top", 306366, 845),
    ("regular/play", 307211, 486),
    ("regular/plus", 307697, 429),
    ("regular/plus-circled", 308126, 982),
    ("regular/question-mark", 309108, 930),
    ("regular/question-mark-circled", 310038, 1448),
    ("regular/quote", 311486, 1256),
    ("regular/radiobutton", 312742, 759),
    ("regular/reader", 313501, 2675),
    ("regular/reload", 316176, 1078),
    ("regular/reset", 317254, 814),
    ("regular/resume", 318068, 755),
    ("regular/rocket", 318823, 2711),
    ("regular/rotate-counter-clockwise", 321534, 1121),
    ("regular/row-spacing", 322655, 1388),
    ("regular/rows", 324043, 344),
    ("regular/ruler-horizontal", 324387, 926),
    ("regular/ruler-square", 325313, 1247),
    ("regular/scissors", 326560, 1485),
    ("regular/section", 328045, 2065),
    ("regular/server", 330110, 1182),
    ("regular/sewing-pin", 331292, 443),
    ("regular/sewing-pin-filled", 331735, 332),
    ("regular/sewing-pin-solid", 332067, 397),
    ("regular/shadow", 332464, 2875),
    ("regular/shadow-inner", 335339, 2884),
    ("regular/shadow-none", 338223, 3324),
    ("regular/shadow-outer", 341547, 2283),
    ("regular/share-1", 343830, 1268),
    ("regular/share-2", 345098, 1240),
    ("regular/shuffle", 346338, 1756),
    ("regular/size", 348094, 853),
    ("regular/sketch-logo", 348947, 2033),
    ("regular/slash", 350980, 182),
    ("regular/slider", 351162, 772),
    ("regular/space-between-horizontally", 351934, 965),
    ("regular/space-between-vertically", 352899, 806),
    ("regular/space-evenly-horizontally", 353705, 1188),
    ("regular/space-evenly-vertically", 354893, 1027),
    ("regular/speaker-loud", 355920, 1576),
    ("regular/speaker-moderate", 357496, 1124),
    ("regular/speaker-off", 358620, 1380),
    ("regular/speaker-quiet", 360000, 1188),
    ("regular/square", 361188, 166),
    ("regular/stack", 361354, 964),
    ("regular/star", 362318, 1438),
    ("regular/star-filled", 363756, 788),
    ("regular/stitches-logo", 364544, 2241),
    ("regular/stop", 366785, 269),
    ("regular/stopwatch", 367054, 1221),
    ("regular/stretch-horizontally", 368275, 693),
    ("regular/stretch-vertically", 368968, 571),
    ("regular/strikethrough", 369539, 841),
    ("regular/sun", 370380, 1867),
    ("regular/switch", 372247, 5059),
    ("regular/symbol", 377306, 1586),
    ("regular/table", 378892, 620),
    ("regular/target", 379512, 1367),
    ("regular/text", 380879, 1773),
    ("regular/text-align-bottom", 382652, 1293),
    ("regular/text-align-center", 383945, 517),
    ("regular/text-align-justify", 384462, 673),
    ("regular/text-align-left", 385135, 511),
    ("regular/text-align-middle", 385646, 1824),
    ("regular/text-align-right", 387470, 517),
    ("regular/text-align-top", 387987, 1289),
    ("regular/text-none", 389276, 1973),
    ("regular/thick-arrow-down", 391249, 709),
    ("regular/thick-arrow-left", 391958, 729),
    ("regular/thick-arrow-right", 392687, 723),
    ("regular/thick-arrow-up", 393410, 683),
    ("regular/timer", 394093, 1071),
    ("regular/tokens", 395164, 1065),
    ("regular/track-next", 396229, 746),
    ("regular/track-previous", 396975, 742),
    ("regular/transform", 397717, 2165),
    ("regular/transparency-grid", 399882, 342),
    ("regular/trash", 400224, 542),
    ("regular/triangle-down", 400766, 159),
    ("regular/triangle-left", 400925, 159),
    ("regular/triangle-right", 401084, 161),
    ("regular/triangle-up", 401245, 157),
    ("regular/twitter-logo", 401402, 2562),
    ("regular/underline", 403964, 779),
    ("regular/update", 404743, 1586),
    ("regular/upload", 406329, 945),
    ("regular/value", 407274, 553),
    ("regular/value-none", 407827, 1042),
    ("regular/vercel-logo", 408869, 222),
    ("regular/video", 409091, 2174),
    ("regular/view-grid", 411265, 606),
    ("regular/view-horizontal", 411871, 575),
    ("regular/view-none", 412446, 707),
    ("regular/view-vertical", 413153, 576),
    ("regular/width", 413729, 890),
    ("regular/zoom-in", 414619, 885),
    ("regular/zoom-out", 415504, 750),
];

/// Distinct icon names (sorted; metadata only).
pub const NAMES: &[&str] = &[
    "accessibility",
    "activity-log",
    "align-baseline",
    "align-bottom",
    "align-center",
    "align-center-horizontally",
    "align-center-vertically",
    "align-end",
    "align-horizontal-centers",
    "align-left",
    "align-right",
    "align-start",
    "align-stretch",
    "align-top",
    "align-vertical-centers",
    "all-sides",
    "angle",
    "archive",
    "arrow-bottom-left",
    "arrow-bottom-right",
    "arrow-down",
    "arrow-left",
    "arrow-right",
    "arrow-top-left",
    "arrow-top-right",
    "arrow-up",
    "aspect-ratio",
    "avatar",
    "backpack",
    "badge",
    "bar-chart",
    "bell",
    "blending-mode",
    "bookmark",
    "bookmark-filled",
    "border-all",
    "border-bottom",
    "border-dashed",
    "border-dotted",
    "border-left",
    "border-none",
    "border-right",
    "border-solid",
    "border-split",
    "border-style",
    "border-top",
    "border-width",
    "box",
    "box-model",
    "button",
    "calendar",
    "camera",
    "card-stack",
    "card-stack-minus",
    "card-stack-plus",
    "caret-down",
    "caret-left",
    "caret-right",
    "caret-sort",
    "caret-up",
    "chat-bubble",
    "check",
    "check-circled",
    "checkbox",
    "chevron-down",
    "chevron-left",
    "chevron-right",
    "chevron-up",
    "circle",
    "circle-backslash",
    "clipboard",
    "clipboard-copy",
    "clock",
    "code",
    "codesandbox-logo",
    "color-wheel",
    "column-spacing",
    "columns",
    "commit",
    "component-1",
    "component-2",
    "component-boolean",
    "component-instance",
    "component-none",
    "component-placeholder",
    "container",
    "cookie",
    "copy",
    "corner-bottom-left",
    "corner-bottom-right",
    "corner-top-left",
    "corner-top-right",
    "corners",
    "countdown-timer",
    "counter-clockwise-clock",
    "crop",
    "cross-1",
    "cross-2",
    "cross-circled",
    "crosshair-1",
    "crosshair-2",
    "crumpled-paper",
    "cube",
    "cursor-arrow",
    "cursor-text",
    "dash",
    "dashboard",
    "database",
    "desktop",
    "dimensions",
    "disc",
    "discord-logo",
    "divider-horizontal",
    "divider-vertical",
    "dot",
    "dot-filled",
    "dot-solid",
    "dots-horizontal",
    "dots-vertical",
    "double-arrow-down",
    "double-arrow-left",
    "double-arrow-right",
    "double-arrow-up",
    "download",
    "drag-handle-dots-1",
    "drag-handle-dots-2",
    "drag-handle-horizontal",
    "drag-handle-vertical",
    "drawing-pin",
    "drawing-pin-filled",
    "drawing-pin-solid",
    "dropdown-menu",
    "enter",
    "enter-full-screen",
    "envelope-closed",
    "envelope-open",
    "eraser",
    "exclamation-circled",
    "exclamation-mark",
    "exclamation-triangle",
    "exit",
    "exit-full-screen",
    "external-link",
    "eye-closed",
    "eye-none",
    "eye-open",
    "face",
    "figma-logo",
    "file",
    "file-minus",
    "file-plus",
    "file-text",
    "filter",
    "font-bold",
    "font-family",
    "font-italic",
    "font-roman",
    "font-size",
    "font-style",
    "frame",
    "framer-logo",
    "gear",
    "github-logo",
    "globe",
    "globe-2",
    "grid",
    "group",
    "half-1",
    "half-2",
    "hamburger-menu",
    "hand",
    "heading",
    "heart",
    "heart-filled",
    "height",
    "hobby-knife",
    "home",
    "iconjar-logo",
    "id-card",
    "image",
    "info-circled",
    "inner-shadow",
    "input",
    "instagram-logo",
    "justify-center",
    "justify-end",
    "justify-start",
    "justify-stretch",
    "keyboard",
    "lap-timer",
    "laptop",
    "layers",
    "layout",
    "letter-case-capitalize",
    "letter-case-lowercase",
    "letter-case-toggle",
    "letter-case-uppercase",
    "letter-spacing",
    "lightning-bolt",
    "line-height",
    "link-1",
    "link-2",
    "link-break-1",
    "link-break-2",
    "link-none-1",
    "link-none-2",
    "linkedin-logo",
    "list-bullet",
    "lock-closed",
    "lock-open-1",
    "lock-open-2",
    "loop",
    "magic-wand",
    "magnifying-glass",
    "margin",
    "mask-off",
    "mask-on",
    "minimize",
    "minus",
    "minus-circled",
    "mix",
    "mixer-horizontal",
    "mixer-vertical",
    "mobile",
    "modulz-logo",
    "moon",
    "move",
    "notion-logo",
    "opacity",
    "open-in-new-window",
    "outer-shadow",
    "overline",
    "padding",
    "panel-bottom",
    "panel-bottom-minimized",
    "panel-left",
    "panel-left-minimized",
    "panel-right",
    "panel-right-minimized",
    "paper-plane",
    "pause",
    "pencil-1",
    "pencil-2",
    "people",
    "person",
    "pie-chart",
    "pilcrow",
    "pin-bottom",
    "pin-left",
    "pin-right",
    "pin-top",
    "play",
    "plus",
    "plus-circled",
    "question-mark",
    "question-mark-circled",
    "quote",
    "radiobutton",
    "reader",
    "reload",
    "reset",
    "resume",
    "rocket",
    "rotate-counter-clockwise",
    "row-spacing",
    "rows",
    "ruler-horizontal",
    "ruler-square",
    "scissors",
    "section",
    "server",
    "sewing-pin",
    "sewing-pin-filled",
    "sewing-pin-solid",
    "shadow",
    "shadow-inner",
    "shadow-none",
    "shadow-outer",
    "share-1",
    "share-2",
    "shuffle",
    "size",
    "sketch-logo",
    "slash",
    "slider",
    "space-between-horizontally",
    "space-between-vertically",
    "space-evenly-horizontally",
    "space-evenly-vertically",
    "speaker-loud",
    "speaker-moderate",
    "speaker-off",
    "speaker-quiet",
    "square",
    "stack",
    "star",
    "star-filled",
    "stitches-logo",
    "stop",
    "stopwatch",
    "stretch-horizontally",
    "stretch-vertically",
    "strikethrough",
    "sun",
    "switch",
    "symbol",
    "table",
    "target",
    "text",
    "text-align-bottom",
    "text-align-center",
    "text-align-justify",
    "text-align-left",
    "text-align-middle",
    "text-align-right",
    "text-align-top",
    "text-none",
    "thick-arrow-down",
    "thick-arrow-left",
    "thick-arrow-right",
    "thick-arrow-up",
    "timer",
    "tokens",
    "track-next",
    "track-previous",
    "transform",
    "transparency-grid",
    "trash",
    "triangle-down",
    "triangle-left",
    "triangle-right",
    "triangle-up",
    "twitter-logo",
    "underline",
    "update",
    "upload",
    "value",
    "value-none",
    "vercel-logo",
    "video",
    "view-grid",
    "view-horizontal",
    "view-none",
    "view-vertical",
    "width",
    "zoom-in",
    "zoom-out",
];

pub const META: super::IconPackMeta = super::IconPackMeta {
    pack: super::IconPack::Radix,
    upstream: "https://github.com/radix-ui/icons",
    license_id: "MIT",
    icon_count: 347,
    styles: &["regular"],
};

pub const Accessibility: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "accessibility", "regular");
pub const ActivityLog: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "activity-log", "regular");
pub const AlignBaseline: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-baseline", "regular");
pub const AlignBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-bottom", "regular");
pub const AlignCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-center", "regular");
pub const AlignCenterHorizontally: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-center-horizontally", "regular");
pub const AlignCenterVertically: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-center-vertically", "regular");
pub const AlignEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-end", "regular");
pub const AlignHorizontalCenters: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-horizontal-centers", "regular");
pub const AlignLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-left", "regular");
pub const AlignRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-right", "regular");
pub const AlignStart: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-start", "regular");
pub const AlignStretch: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-stretch", "regular");
pub const AlignTop: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-top", "regular");
pub const AlignVerticalCenters: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "align-vertical-centers", "regular");
pub const AllSides: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "all-sides", "regular");
pub const Angle: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "angle", "regular");
pub const Archive: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "archive", "regular");
pub const ArrowBottomLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "arrow-bottom-left", "regular");
pub const ArrowBottomRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "arrow-bottom-right", "regular");
pub const ArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "arrow-down", "regular");
pub const ArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "arrow-left", "regular");
pub const ArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "arrow-right", "regular");
pub const ArrowTopLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "arrow-top-left", "regular");
pub const ArrowTopRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "arrow-top-right", "regular");
pub const ArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "arrow-up", "regular");
pub const AspectRatio: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "aspect-ratio", "regular");
pub const Avatar: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "avatar", "regular");
pub const Backpack: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "backpack", "regular");
pub const Badge: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "badge", "regular");
pub const BarChart: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "bar-chart", "regular");
pub const Bell: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "bell", "regular");
pub const BlendingMode: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "blending-mode", "regular");
pub const Bookmark: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "bookmark", "regular");
pub const BookmarkFilled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "bookmark-filled", "regular");
pub const BorderAll: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "border-all", "regular");
pub const BorderBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "border-bottom", "regular");
pub const BorderDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "border-dashed", "regular");
pub const BorderDotted: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "border-dotted", "regular");
pub const BorderLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "border-left", "regular");
pub const BorderNone: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "border-none", "regular");
pub const BorderRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "border-right", "regular");
pub const BorderSolid: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "border-solid", "regular");
pub const BorderSplit: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "border-split", "regular");
pub const BorderStyle: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "border-style", "regular");
pub const BorderTop: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "border-top", "regular");
pub const BorderWidth: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "border-width", "regular");
pub const Box: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "box", "regular");
pub const BoxModel: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "box-model", "regular");
pub const Button: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "button", "regular");
pub const Calendar: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "calendar", "regular");
pub const Camera: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "camera", "regular");
pub const CardStack: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "card-stack", "regular");
pub const CardStackMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "card-stack-minus", "regular");
pub const CardStackPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "card-stack-plus", "regular");
pub const CaretDown: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "caret-down", "regular");
pub const CaretLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "caret-left", "regular");
pub const CaretRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "caret-right", "regular");
pub const CaretSort: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "caret-sort", "regular");
pub const CaretUp: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "caret-up", "regular");
pub const ChatBubble: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "chat-bubble", "regular");
pub const Check: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "check", "regular");
pub const CheckCircled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "check-circled", "regular");
pub const Checkbox: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "checkbox", "regular");
pub const ChevronDown: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "chevron-down", "regular");
pub const ChevronLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "chevron-left", "regular");
pub const ChevronRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "chevron-right", "regular");
pub const ChevronUp: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "chevron-up", "regular");
pub const Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "circle", "regular");
pub const CircleBackslash: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "circle-backslash", "regular");
pub const Clipboard: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "clipboard", "regular");
pub const ClipboardCopy: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "clipboard-copy", "regular");
pub const Clock: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "clock", "regular");
pub const Code: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "code", "regular");
pub const CodesandboxLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "codesandbox-logo", "regular");
pub const ColorWheel: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "color-wheel", "regular");
pub const ColumnSpacing: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "column-spacing", "regular");
pub const Columns: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "columns", "regular");
pub const Commit: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "commit", "regular");
pub const Component1: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "component-1", "regular");
pub const Component2: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "component-2", "regular");
pub const ComponentBoolean: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "component-boolean", "regular");
pub const ComponentInstance: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "component-instance", "regular");
pub const ComponentNone: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "component-none", "regular");
pub const ComponentPlaceholder: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "component-placeholder", "regular");
pub const Container: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "container", "regular");
pub const Cookie: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "cookie", "regular");
pub const Copy: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "copy", "regular");
pub const CornerBottomLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "corner-bottom-left", "regular");
pub const CornerBottomRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "corner-bottom-right", "regular");
pub const CornerTopLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "corner-top-left", "regular");
pub const CornerTopRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "corner-top-right", "regular");
pub const Corners: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "corners", "regular");
pub const CountdownTimer: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "countdown-timer", "regular");
pub const CounterClockwiseClock: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "counter-clockwise-clock", "regular");
pub const Crop: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "crop", "regular");
pub const Cross1: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "cross-1", "regular");
pub const Cross2: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "cross-2", "regular");
pub const CrossCircled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "cross-circled", "regular");
pub const Crosshair1: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "crosshair-1", "regular");
pub const Crosshair2: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "crosshair-2", "regular");
pub const CrumpledPaper: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "crumpled-paper", "regular");
pub const Cube: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "cube", "regular");
pub const CursorArrow: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "cursor-arrow", "regular");
pub const CursorText: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "cursor-text", "regular");
pub const Dash: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "dash", "regular");
pub const Dashboard: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "dashboard", "regular");
pub const Database: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "database", "regular");
pub const Desktop: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "desktop", "regular");
pub const Dimensions: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "dimensions", "regular");
pub const Disc: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "disc", "regular");
pub const DiscordLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "discord-logo", "regular");
pub const DividerHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "divider-horizontal", "regular");
pub const DividerVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "divider-vertical", "regular");
pub const Dot: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "dot", "regular");
pub const DotFilled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "dot-filled", "regular");
pub const DotSolid: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "dot-solid", "regular");
pub const DotsHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "dots-horizontal", "regular");
pub const DotsVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "dots-vertical", "regular");
pub const DoubleArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "double-arrow-down", "regular");
pub const DoubleArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "double-arrow-left", "regular");
pub const DoubleArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "double-arrow-right", "regular");
pub const DoubleArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "double-arrow-up", "regular");
pub const Download: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "download", "regular");
pub const DragHandleDots1: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "drag-handle-dots-1", "regular");
pub const DragHandleDots2: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "drag-handle-dots-2", "regular");
pub const DragHandleHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "drag-handle-horizontal", "regular");
pub const DragHandleVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "drag-handle-vertical", "regular");
pub const DrawingPin: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "drawing-pin", "regular");
pub const DrawingPinFilled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "drawing-pin-filled", "regular");
pub const DrawingPinSolid: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "drawing-pin-solid", "regular");
pub const DropdownMenu: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "dropdown-menu", "regular");
pub const Enter: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "enter", "regular");
pub const EnterFullScreen: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "enter-full-screen", "regular");
pub const EnvelopeClosed: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "envelope-closed", "regular");
pub const EnvelopeOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "envelope-open", "regular");
pub const Eraser: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "eraser", "regular");
pub const ExclamationCircled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "exclamation-circled", "regular");
pub const ExclamationMark: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "exclamation-mark", "regular");
pub const ExclamationTriangle: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "exclamation-triangle", "regular");
pub const Exit: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "exit", "regular");
pub const ExitFullScreen: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "exit-full-screen", "regular");
pub const ExternalLink: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "external-link", "regular");
pub const EyeClosed: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "eye-closed", "regular");
pub const EyeNone: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "eye-none", "regular");
pub const EyeOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "eye-open", "regular");
pub const Face: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "face", "regular");
pub const FigmaLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "figma-logo", "regular");
pub const File: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "file", "regular");
pub const FileMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "file-minus", "regular");
pub const FilePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "file-plus", "regular");
pub const FileText: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "file-text", "regular");
pub const Filter: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "filter", "regular");
pub const FontBold: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "font-bold", "regular");
pub const FontFamily: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "font-family", "regular");
pub const FontItalic: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "font-italic", "regular");
pub const FontRoman: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "font-roman", "regular");
pub const FontSize: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "font-size", "regular");
pub const FontStyle: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "font-style", "regular");
pub const Frame: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "frame", "regular");
pub const FramerLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "framer-logo", "regular");
pub const Gear: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "gear", "regular");
pub const GithubLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "github-logo", "regular");
pub const Globe: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "globe", "regular");
pub const Globe2: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "globe-2", "regular");
pub const Grid: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "grid", "regular");
pub const Group: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "group", "regular");
pub const Half1: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "half-1", "regular");
pub const Half2: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "half-2", "regular");
pub const HamburgerMenu: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "hamburger-menu", "regular");
pub const Hand: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "hand", "regular");
pub const Heading: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "heading", "regular");
pub const Heart: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "heart", "regular");
pub const HeartFilled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "heart-filled", "regular");
pub const Height: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "height", "regular");
pub const HobbyKnife: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "hobby-knife", "regular");
pub const Home: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "home", "regular");
pub const IconjarLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "iconjar-logo", "regular");
pub const IdCard: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "id-card", "regular");
pub const Image: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "image", "regular");
pub const InfoCircled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "info-circled", "regular");
pub const InnerShadow: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "inner-shadow", "regular");
pub const Input: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "input", "regular");
pub const InstagramLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "instagram-logo", "regular");
pub const JustifyCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "justify-center", "regular");
pub const JustifyEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "justify-end", "regular");
pub const JustifyStart: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "justify-start", "regular");
pub const JustifyStretch: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "justify-stretch", "regular");
pub const Keyboard: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "keyboard", "regular");
pub const LapTimer: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "lap-timer", "regular");
pub const Laptop: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "laptop", "regular");
pub const Layers: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "layers", "regular");
pub const Layout: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "layout", "regular");
pub const LetterCaseCapitalize: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "letter-case-capitalize", "regular");
pub const LetterCaseLowercase: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "letter-case-lowercase", "regular");
pub const LetterCaseToggle: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "letter-case-toggle", "regular");
pub const LetterCaseUppercase: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "letter-case-uppercase", "regular");
pub const LetterSpacing: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "letter-spacing", "regular");
pub const LightningBolt: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "lightning-bolt", "regular");
pub const LineHeight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "line-height", "regular");
pub const Link1: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "link-1", "regular");
pub const Link2: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "link-2", "regular");
pub const LinkBreak1: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "link-break-1", "regular");
pub const LinkBreak2: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "link-break-2", "regular");
pub const LinkNone1: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "link-none-1", "regular");
pub const LinkNone2: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "link-none-2", "regular");
pub const LinkedinLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "linkedin-logo", "regular");
pub const ListBullet: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "list-bullet", "regular");
pub const LockClosed: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "lock-closed", "regular");
pub const LockOpen1: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "lock-open-1", "regular");
pub const LockOpen2: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "lock-open-2", "regular");
pub const Loop: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "loop", "regular");
pub const MagicWand: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "magic-wand", "regular");
pub const MagnifyingGlass: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "magnifying-glass", "regular");
pub const Margin: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "margin", "regular");
pub const MaskOff: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "mask-off", "regular");
pub const MaskOn: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "mask-on", "regular");
pub const Minimize: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "minimize", "regular");
pub const Minus: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "minus", "regular");
pub const MinusCircled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "minus-circled", "regular");
pub const Mix: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "mix", "regular");
pub const MixerHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "mixer-horizontal", "regular");
pub const MixerVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "mixer-vertical", "regular");
pub const Mobile: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "mobile", "regular");
pub const ModulzLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "modulz-logo", "regular");
pub const Moon: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "moon", "regular");
pub const Move: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "move", "regular");
pub const NotionLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "notion-logo", "regular");
pub const Opacity: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "opacity", "regular");
pub const OpenInNewWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "open-in-new-window", "regular");
pub const OuterShadow: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "outer-shadow", "regular");
pub const Overline: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "overline", "regular");
pub const Padding: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "padding", "regular");
pub const PanelBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "panel-bottom", "regular");
pub const PanelBottomMinimized: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "panel-bottom-minimized", "regular");
pub const PanelLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "panel-left", "regular");
pub const PanelLeftMinimized: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "panel-left-minimized", "regular");
pub const PanelRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "panel-right", "regular");
pub const PanelRightMinimized: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "panel-right-minimized", "regular");
pub const PaperPlane: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "paper-plane", "regular");
pub const Pause: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "pause", "regular");
pub const Pencil1: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "pencil-1", "regular");
pub const Pencil2: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "pencil-2", "regular");
pub const People: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "people", "regular");
pub const Person: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "person", "regular");
pub const PieChart: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "pie-chart", "regular");
pub const Pilcrow: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "pilcrow", "regular");
pub const PinBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "pin-bottom", "regular");
pub const PinLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "pin-left", "regular");
pub const PinRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "pin-right", "regular");
pub const PinTop: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "pin-top", "regular");
pub const Play: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "play", "regular");
pub const Plus: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "plus", "regular");
pub const PlusCircled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "plus-circled", "regular");
pub const QuestionMark: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "question-mark", "regular");
pub const QuestionMarkCircled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "question-mark-circled", "regular");
pub const Quote: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "quote", "regular");
pub const Radiobutton: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "radiobutton", "regular");
pub const Reader: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "reader", "regular");
pub const Reload: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "reload", "regular");
pub const Reset: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "reset", "regular");
pub const Resume: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "resume", "regular");
pub const Rocket: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "rocket", "regular");
pub const RotateCounterClockwise: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "rotate-counter-clockwise", "regular");
pub const RowSpacing: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "row-spacing", "regular");
pub const Rows: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "rows", "regular");
pub const RulerHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "ruler-horizontal", "regular");
pub const RulerSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "ruler-square", "regular");
pub const Scissors: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "scissors", "regular");
pub const Section: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "section", "regular");
pub const Server: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "server", "regular");
pub const SewingPin: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "sewing-pin", "regular");
pub const SewingPinFilled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "sewing-pin-filled", "regular");
pub const SewingPinSolid: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "sewing-pin-solid", "regular");
pub const Shadow: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "shadow", "regular");
pub const ShadowInner: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "shadow-inner", "regular");
pub const ShadowNone: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "shadow-none", "regular");
pub const ShadowOuter: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "shadow-outer", "regular");
pub const Share1: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "share-1", "regular");
pub const Share2: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "share-2", "regular");
pub const Shuffle: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "shuffle", "regular");
pub const Size: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "size", "regular");
pub const SketchLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "sketch-logo", "regular");
pub const Slash: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "slash", "regular");
pub const Slider: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "slider", "regular");
pub const SpaceBetweenHorizontally: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "space-between-horizontally", "regular");
pub const SpaceBetweenVertically: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "space-between-vertically", "regular");
pub const SpaceEvenlyHorizontally: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "space-evenly-horizontally", "regular");
pub const SpaceEvenlyVertically: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "space-evenly-vertically", "regular");
pub const SpeakerLoud: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "speaker-loud", "regular");
pub const SpeakerModerate: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "speaker-moderate", "regular");
pub const SpeakerOff: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "speaker-off", "regular");
pub const SpeakerQuiet: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "speaker-quiet", "regular");
pub const Square: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "square", "regular");
pub const Stack: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "stack", "regular");
pub const Star: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "star", "regular");
pub const StarFilled: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "star-filled", "regular");
pub const StitchesLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "stitches-logo", "regular");
pub const Stop: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "stop", "regular");
pub const Stopwatch: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "stopwatch", "regular");
pub const StretchHorizontally: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "stretch-horizontally", "regular");
pub const StretchVertically: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "stretch-vertically", "regular");
pub const Strikethrough: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "strikethrough", "regular");
pub const Sun: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "sun", "regular");
pub const Switch: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "switch", "regular");
pub const Symbol: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "symbol", "regular");
pub const Table: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "table", "regular");
pub const Target: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "target", "regular");
pub const Text: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "text", "regular");
pub const TextAlignBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "text-align-bottom", "regular");
pub const TextAlignCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "text-align-center", "regular");
pub const TextAlignJustify: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "text-align-justify", "regular");
pub const TextAlignLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "text-align-left", "regular");
pub const TextAlignMiddle: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "text-align-middle", "regular");
pub const TextAlignRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "text-align-right", "regular");
pub const TextAlignTop: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "text-align-top", "regular");
pub const TextNone: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "text-none", "regular");
pub const ThickArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "thick-arrow-down", "regular");
pub const ThickArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "thick-arrow-left", "regular");
pub const ThickArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "thick-arrow-right", "regular");
pub const ThickArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "thick-arrow-up", "regular");
pub const Timer: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "timer", "regular");
pub const Tokens: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "tokens", "regular");
pub const TrackNext: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "track-next", "regular");
pub const TrackPrevious: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "track-previous", "regular");
pub const Transform: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "transform", "regular");
pub const TransparencyGrid: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "transparency-grid", "regular");
pub const Trash: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "trash", "regular");
pub const TriangleDown: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "triangle-down", "regular");
pub const TriangleLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "triangle-left", "regular");
pub const TriangleRight: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "triangle-right", "regular");
pub const TriangleUp: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "triangle-up", "regular");
pub const TwitterLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "twitter-logo", "regular");
pub const Underline: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "underline", "regular");
pub const Update: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "update", "regular");
pub const Upload: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "upload", "regular");
pub const Value: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "value", "regular");
pub const ValueNone: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "value-none", "regular");
pub const VercelLogo: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "vercel-logo", "regular");
pub const Video: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "video", "regular");
pub const ViewGrid: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "view-grid", "regular");
pub const ViewHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "view-horizontal", "regular");
pub const ViewNone: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "view-none", "regular");
pub const ViewVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "view-vertical", "regular");
pub const Width: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "width", "regular");
pub const ZoomIn: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "zoom-in", "regular");
pub const ZoomOut: super::PackIcon = super::PackIcon::new(super::IconPack::Radix, "zoom-out", "regular");
