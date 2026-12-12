// heroicons icons (pinned upstream: https://github.com/tailwindlabs/heroicons, license: MIT).

pub const BLOB: &[u8] = include_bytes!("../../assets/icons/heroicons.blob");

/// (key `<style>/<name>`, byte offset, byte length), sorted by key.
pub const INDEX: &[(&str, u32, u32)] = &[
    ("outline/academic-cap", 0, 686),
    ("outline/adjustments-horizontal", 686, 432),
    ("outline/adjustments-vertical", 1118, 431),
    ("outline/archive-box", 1549, 477),
    ("outline/archive-box-arrow-down", 2026, 494),
    ("outline/archive-box-x-mark", 2520, 539),
    ("outline/arrow-down", 3059, 258),
    ("outline/arrow-down-circle", 3317, 289),
    ("outline/arrow-down-left", 3606, 261),
    ("outline/arrow-down-on-square", 3867, 374),
    ("outline/arrow-down-on-square-stack", 4241, 485),
    ("outline/arrow-down-right", 4726, 258),
    ("outline/arrow-down-tray", 4984, 330),
    ("outline/arrow-left", 5314, 257),
    ("outline/arrow-left-circle", 5571, 288),
    ("outline/arrow-left-end-on-rectangle", 5859, 375),
    ("outline/arrow-left-on-rectangle", 6234, 375),
    ("outline/arrow-left-start-on-rectangle", 6609, 371),
    ("outline/arrow-long-down", 6980, 262),
    ("outline/arrow-long-left", 7242, 260),
    ("outline/arrow-long-right", 7502, 261),
    ("outline/arrow-long-up", 7763, 259),
    ("outline/arrow-path", 8022, 389),
    ("outline/arrow-path-rounded-square", 8411, 549),
    ("outline/arrow-right", 8960, 257),
    ("outline/arrow-right-circle", 9217, 289),
    ("outline/arrow-right-end-on-rectangle", 9506, 372),
    ("outline/arrow-right-on-rectangle", 9878, 368),
    ("outline/arrow-right-start-on-rectangle", 10246, 368),
    ("outline/arrow-small-down", 10614, 265),
    ("outline/arrow-small-left", 10879, 265),
    ("outline/arrow-small-right", 11144, 265),
    ("outline/arrow-small-up", 11409, 265),
    ("outline/arrow-top-right-on-square", 11674, 354),
    ("outline/arrow-trending-down", 12028, 331),
    ("outline/arrow-trending-up", 12359, 326),
    ("outline/arrow-turn-down-left", 12685, 276),
    ("outline/arrow-turn-down-right", 12961, 276),
    ("outline/arrow-turn-left-down", 13237, 278),
    ("outline/arrow-turn-left-up", 13515, 278),
    ("outline/arrow-turn-right-down", 13793, 278),
    ("outline/arrow-turn-right-up", 14071, 279),
    ("outline/arrow-turn-up-left", 14350, 276),
    ("outline/arrow-turn-up-right", 14626, 276),
    ("outline/arrow-up", 14902, 256),
    ("outline/arrow-up-circle", 15158, 288),
    ("outline/arrow-up-left", 15446, 262),
    ("outline/arrow-up-on-square", 15708, 370),
    ("outline/arrow-up-on-square-stack", 16078, 485),
    ("outline/arrow-up-right", 16563, 260),
    ("outline/arrow-up-tray", 16823, 328),
    ("outline/arrow-uturn-down", 17151, 263),
    ("outline/arrow-uturn-left", 17414, 264),
    ("outline/arrow-uturn-right", 17678, 263),
    ("outline/arrow-uturn-up", 17941, 264),
    ("outline/arrows-pointing-in", 18205, 355),
    ("outline/arrows-pointing-out", 18560, 371),
    ("outline/arrows-right-left", 18931, 296),
    ("outline/arrows-up-down", 19227, 295),
    ("outline/at-symbol", 19522, 345),
    ("outline/backspace", 19867, 470),
    ("outline/backward", 20337, 472),
    ("outline/banknotes", 20809, 718),
    ("outline/bars-2", 21527, 250),
    ("outline/bars-3", 21777, 266),
    ("outline/bars-3-bottom-left", 22043, 264),
    ("outline/bars-3-bottom-right", 22307, 264),
    ("outline/bars-3-center-left", 22571, 264),
    ("outline/bars-4", 22835, 282),
    ("outline/bars-arrow-down", 23117, 298),
    ("outline/bars-arrow-up", 23415, 296),
    ("outline/battery-0", 23711, 423),
    ("outline/battery-100", 24134, 448),
    ("outline/battery-50", 24582, 450),
    ("outline/beaker", 25032, 653),
    ("outline/bell", 25685, 436),
    ("outline/bell-alert", 26121, 509),
    ("outline/bell-slash", 26630, 516),
    ("outline/bell-snooze", 27146, 457),
    ("outline/bold", 27603, 523),
    ("outline/bolt", 28126, 281),
    ("outline/bolt-slash", 28407, 386),
    ("outline/book-open", 28793, 464),
    ("outline/bookmark", 29257, 352),
    ("outline/bookmark-slash", 29609, 415),
    ("outline/bookmark-square", 30024, 381),
    ("outline/briefcase", 30405, 809),
    ("outline/bug-ant", 31214, 1160),
    ("outline/building-library", 32374, 379),
    ("outline/building-office", 32753, 403),
    ("outline/building-office-2", 33156, 520),
    ("outline/building-storefront", 33676, 751),
    ("outline/cake", 34427, 928),
    ("outline/calculator", 35355, 872),
    ("outline/calendar", 36227, 447),
    ("outline/calendar-date-range", 36674, 718),
    ("outline/calendar-days", 37392, 777),
    ("outline/camera", 38169, 730),
    ("outline/chart-bar", 38899, 670),
    ("outline/chart-bar-square", 39569, 380),
    ("outline/chart-pie", 39949, 361),
    ("outline/chat-bubble-bottom-center", 40310, 562),
    ("outline/chat-bubble-bottom-center-text", 40872, 574),
    ("outline/chat-bubble-left", 41446, 533),
    ("outline/chat-bubble-left-ellipsis", 41979, 712),
    ("outline/chat-bubble-left-right", 42691, 740),
    ("outline/chat-bubble-oval-left", 43431, 448),
    ("outline/chat-bubble-oval-left-ellipsis", 43879, 643),
    ("outline/check", 44522, 243),
    ("outline/check-badge", 44765, 703),
    ("outline/check-circle", 45468, 284),
    ("outline/chevron-double-down", 45752, 269),
    ("outline/chevron-double-left", 46021, 270),
    ("outline/chevron-double-right", 46291, 268),
    ("outline/chevron-double-up", 46559, 337),
    ("outline/chevron-down", 46896, 248),
    ("outline/chevron-left", 47144, 249),
    ("outline/chevron-right", 47393, 247),
    ("outline/chevron-up", 47640, 248),
    ("outline/chevron-up-down", 47888, 271),
    ("outline/circle-stack", 48159, 579),
    ("outline/clipboard", 48738, 590),
    ("outline/clipboard-document", 49328, 784),
    ("outline/clipboard-document-check", 50112, 764),
    ("outline/clipboard-document-list", 50876, 818),
    ("outline/clock", 51694, 270),
    ("outline/cloud", 51964, 360),
    ("outline/cloud-arrow-down", 52324, 366),
    ("outline/cloud-arrow-up", 52690, 369),
    ("outline/code-bracket", 53059, 292),
    ("outline/code-bracket-square", 53351, 391),
    ("outline/cog", 53742, 671),
    ("outline/cog-6-tooth", 54413, 1319),
    ("outline/cog-8-tooth", 55732, 1393),
    ("outline/command-line", 57125, 371),
    ("outline/computer-desktop", 57496, 490),
    ("outline/cpu-chip", 57986, 493),
    ("outline/credit-card", 58479, 400),
    ("outline/cube", 58879, 305),
    ("outline/cube-transparent", 59184, 488),
    ("outline/currency-bangladeshi", 59672, 418),
    ("outline/currency-dollar", 60090, 456),
    ("outline/currency-euro", 60546, 320),
    ("outline/currency-pound", 60866, 450),
    ("outline/currency-rupee", 61316, 301),
    ("outline/currency-yen", 61617, 305),
    ("outline/cursor-arrow-rays", 61922, 402),
    ("outline/cursor-arrow-ripple", 62324, 375),
    ("outline/device-phone-mobile", 62699, 386),
    ("outline/device-tablet", 63085, 365),
    ("outline/divide", 63450, 401),
    ("outline/document", 63851, 479),
    ("outline/document-arrow-down", 64330, 506),
    ("outline/document-arrow-up", 64836, 506),
    ("outline/document-chart-bar", 65342, 508),
    ("outline/document-check", 65850, 508),
    ("outline/document-currency-bangladeshi", 66358, 622),
    ("outline/document-currency-dollar", 66980, 730),
    ("outline/document-currency-euro", 67710, 615),
    ("outline/document-currency-pound", 68325, 643),
    ("outline/document-currency-rupee", 68968, 559),
    ("outline/document-currency-yen", 69527, 543),
    ("outline/document-duplicate", 70070, 691),
    ("outline/document-magnifying-glass", 70761, 564),
    ("outline/document-minus", 71325, 489),
    ("outline/document-plus", 71814, 494),
    ("outline/document-text", 72308, 504),
    ("outline/ellipsis-horizontal", 72812, 365),
    ("outline/ellipsis-horizontal-circle", 73177, 439),
    ("outline/ellipsis-vertical", 73616, 362),
    ("outline/envelope", 73978, 476),
    ("outline/envelope-open", 74454, 590),
    ("outline/equals", 75044, 250),
    ("outline/exclamation-circle", 75294, 297),
    ("outline/exclamation-triangle", 75591, 398),
    ("outline/eye", 75989, 504),
    ("outline/eye-dropper", 76493, 458),
    ("outline/eye-slash", 76951, 554),
    ("outline/face-frown", 77505, 556),
    ("outline/face-smile", 78061, 520),
    ("outline/film", 78581, 1982),
    ("outline/finger-print", 80563, 527),
    ("outline/fire", 81090, 544),
    ("outline/flag", 81634, 421),
    ("outline/folder", 82055, 481),
    ("outline/folder-arrow-down", 82536, 436),
    ("outline/folder-minus", 82972, 419),
    ("outline/folder-open", 83391, 558),
    ("outline/folder-plus", 83949, 425),
    ("outline/forward", 84374, 468),
    ("outline/funnel", 84842, 521),
    ("outline/gif", 85363, 508),
    ("outline/gift", 85871, 551),
    ("outline/gift-top", 86422, 650),
    ("outline/globe-alt", 87072, 697),
    ("outline/globe-americas", 87769, 814),
    ("outline/globe-asia-australia", 88583, 899),
    ("outline/globe-europe-africa", 89482, 965),
    ("outline/h1", 90447, 331),
    ("outline/h2", 90778, 465),
    ("outline/h3", 91243, 502),
    ("outline/hand-raised", 91745, 666),
    ("outline/hand-thumb-down", 92411, 984),
    ("outline/hand-thumb-up", 93395, 945),
    ("outline/hashtag", 94340, 286),
    ("outline/heart", 94626, 379),
    ("outline/home", 95005, 456),
    ("outline/home-modern", 95461, 455),
    ("outline/identification", 95916, 538),
    ("outline/inbox", 96454, 587),
    ("outline/inbox-arrow-down", 97041, 612),
    ("outline/inbox-stack", 97653, 873),
    ("outline/information-circle", 98526, 374),
    ("outline/italic", 98900, 297),
    ("outline/key", 99197, 429),
    ("outline/language", 99626, 464),
    ("outline/lifebuoy", 100090, 1222),
    ("outline/light-bulb", 101312, 468),
    ("outline/link", 101780, 391),
    ("outline/link-slash", 102171, 551),
    ("outline/list-bullet", 102722, 499),
    ("outline/lock-closed", 103221, 397),
    ("outline/lock-open", 103618, 397),
    ("outline/magnifying-glass", 104015, 299),
    ("outline/magnifying-glass-circle", 104314, 348),
    ("outline/magnifying-glass-minus", 104662, 312),
    ("outline/magnifying-glass-plus", 104974, 317),
    ("outline/map", 105291, 546),
    ("outline/map-pin", 105837, 400),
    ("outline/megaphone", 106237, 841),
    ("outline/microphone", 107078, 360),
    ("outline/minus", 107438, 230),
    ("outline/minus-circle", 107668, 266),
    ("outline/minus-small", 107934, 230),
    ("outline/moon", 108164, 402),
    ("outline/musical-note", 108566, 483),
    ("outline/newspaper", 109049, 500),
    ("outline/no-symbol", 109549, 320),
    ("outline/numbered-list", 109869, 465),
    ("outline/paint-brush", 110334, 577),
    ("outline/paper-airplane", 110911, 319),
    ("outline/paper-clip", 111230, 382),
    ("outline/pause", 111612, 253),
    ("outline/pause-circle", 111865, 278),
    ("outline/pencil", 112143, 385),
    ("outline/pencil-square", 112528, 478),
    ("outline/percent-badge", 113006, 888),
    ("outline/phone", 113894, 575),
    ("outline/phone-arrow-down-left", 114469, 599),
    ("outline/phone-arrow-up-right", 115068, 597),
    ("outline/phone-x-mark", 115665, 626),
    ("outline/photo", 116291, 533),
    ("outline/play", 116824, 348),
    ("outline/play-circle", 117172, 439),
    ("outline/play-pause", 117611, 363),
    ("outline/plus", 117974, 244),
    ("outline/plus-circle", 118218, 271),
    ("outline/plus-small", 118489, 236),
    ("outline/power", 118725, 260),
    ("outline/presentation-chart-bar", 118985, 432),
    ("outline/presentation-chart-line", 119417, 457),
    ("outline/printer", 119874, 833),
    ("outline/puzzle-piece", 120707, 1296),
    ("outline/qr-code", 122003, 960),
    ("outline/question-mark-circle", 122963, 421),
    ("outline/queue-list", 123384, 339),
    ("outline/radio", 123723, 1243),
    ("outline/receipt-percent", 124966, 542),
    ("outline/receipt-refund", 125508, 452),
    ("outline/rectangle-group", 125960, 672),
    ("outline/rectangle-stack", 126632, 588),
    ("outline/rocket-launch", 127220, 652),
    ("outline/rss", 127872, 356),
    ("outline/scale", 128228, 728),
    ("outline/scissors", 128956, 795),
    ("outline/server", 129751, 519),
    ("outline/server-stack", 130270, 594),
    ("outline/share", 130864, 483),
    ("outline/shield-check", 131347, 432),
    ("outline/shield-exclamation", 131779, 442),
    ("outline/shopping-bag", 132221, 524),
    ("outline/shopping-cart", 132745, 497),
    ("outline/signal", 133242, 520),
    ("outline/signal-slash", 133762, 560),
    ("outline/slash", 134322, 238),
    ("outline/sparkles", 134560, 833),
    ("outline/speaker-wave", 135393, 495),
    ("outline/speaker-x-mark", 135888, 494),
    ("outline/square-2-stack", 136382, 460),
    ("outline/square-3-stack-3d", 136842, 417),
    ("outline/squares-2x2", 137259, 724),
    ("outline/squares-plus", 137983, 648),
    ("outline/star", 138631, 589),
    ("outline/stop", 139220, 345),
    ("outline/stop-circle", 139565, 452),
    ("outline/strikethrough", 140017, 498),
    ("outline/sun", 140515, 415),
    ("outline/swatch", 140930, 629),
    ("outline/table-cells", 141559, 1458),
    ("outline/tag", 143017, 509),
    ("outline/ticket", 143526, 498),
    ("outline/trash", 144024, 635),
    ("outline/trophy", 144659, 867),
    ("outline/truck", 145526, 639),
    ("outline/tv", 146165, 402),
    ("outline/underline", 146567, 277),
    ("outline/user", 146844, 373),
    ("outline/user-circle", 147217, 421),
    ("outline/user-group", 147638, 732),
    ("outline/user-minus", 148370, 404),
    ("outline/user-plus", 148774, 421),
    ("outline/users", 149195, 599),
    ("outline/variable", 149794, 512),
    ("outline/video-camera", 150306, 426),
    ("outline/video-camera-slash", 150732, 513),
    ("outline/view-columns", 151245, 389),
    ("outline/viewfinder-circle", 151634, 409),
    ("outline/wallet", 152043, 489),
    ("outline/wifi", 152532, 399),
    ("outline/window", 152931, 437),
    ("outline/wrench", 153368, 582),
    ("outline/wrench-screwdriver", 153950, 743),
    ("outline/x-circle", 154693, 291),
    ("outline/x-mark", 154984, 242),
    ("solid/academic-cap", 155226, 1164),
    ("solid/adjustments-horizontal", 156390, 699),
    ("solid/adjustments-vertical", 157089, 704),
    ("solid/archive-box", 157793, 499),
    ("solid/archive-box-arrow-down", 158292, 580),
    ("solid/archive-box-x-mark", 158872, 627),
    ("solid/arrow-down", 159499, 344),
    ("solid/arrow-down-circle", 159843, 420),
    ("solid/arrow-down-left", 160263, 334),
    ("solid/arrow-down-on-square", 160597, 394),
    ("solid/arrow-down-on-square-stack", 160991, 552),
    ("solid/arrow-down-right", 161543, 333),
    ("solid/arrow-down-tray", 161876, 515),
    ("solid/arrow-left", 162391, 342),
    ("solid/arrow-left-circle", 162733, 421),
    ("solid/arrow-left-end-on-rectangle", 163154, 562),
    ("solid/arrow-left-on-rectangle", 163716, 562),
    ("solid/arrow-left-start-on-rectangle", 164278, 559),
    ("solid/arrow-long-down", 164837, 348),
    ("solid/arrow-long-left", 165185, 345),
    ("solid/arrow-long-right", 165530, 346),
    ("solid/arrow-long-up", 165876, 328),
    ("solid/arrow-path", 166204, 579),
    ("solid/arrow-path-rounded-square", 166783, 1045),
    ("solid/arrow-right", 167828, 342),
    ("solid/arrow-right-circle", 168170, 420),
    ("solid/arrow-right-end-on-rectangle", 168590, 563),
    ("solid/arrow-right-on-rectangle", 169153, 559),
    ("solid/arrow-right-start-on-rectangle", 169712, 559),
    ("solid/arrow-small-down", 170271, 350),
    ("solid/arrow-small-left", 170621, 350),
    ("solid/arrow-small-right", 170971, 351),
    ("solid/arrow-small-up", 171322, 351),
    ("solid/arrow-top-right-on-square", 171673, 513),
    ("solid/arrow-trending-down", 172186, 520),
    ("solid/arrow-trending-up", 172706, 514),
    ("solid/arrow-turn-down-left", 173220, 385),
    ("solid/arrow-turn-down-right", 173605, 386),
    ("solid/arrow-turn-left-down", 173991, 390),
    ("solid/arrow-turn-left-up", 174381, 391),
    ("solid/arrow-turn-right-down", 174772, 390),
    ("solid/arrow-turn-right-up", 175162, 391),
    ("solid/arrow-turn-up-left", 175553, 388),
    ("solid/arrow-turn-up-right", 175941, 388),
    ("solid/arrow-up", 176329, 325),
    ("solid/arrow-up-circle", 176654, 419),
    ("solid/arrow-up-left", 177073, 317),
    ("solid/arrow-up-on-square", 177390, 374),
    ("solid/arrow-up-on-square-stack", 177764, 511),
    ("solid/arrow-up-right", 178275, 317),
    ("solid/arrow-up-tray", 178592, 497),
    ("solid/arrow-uturn-down", 179089, 390),
    ("solid/arrow-uturn-left", 179479, 383),
    ("solid/arrow-uturn-right", 179862, 384),
    ("solid/arrow-uturn-up", 180246, 384),
    ("solid/arrows-pointing-in", 180630, 751),
    ("solid/arrows-pointing-out", 181381, 747),
    ("solid/arrows-right-left", 182128, 503),
    ("solid/arrows-up-down", 182631, 490),
    ("solid/at-symbol", 183121, 688),
    ("solid/backspace", 183809, 527),
    ("solid/backward", 184336, 373),
    ("solid/banknotes", 184709, 805),
    ("solid/bars-2", 185514, 333),
    ("solid/bars-3", 185847, 412),
    ("solid/bars-3-bottom-left", 186259, 410),
    ("solid/bars-3-bottom-right", 186669, 413),
    ("solid/bars-3-center-left", 187082, 410),
    ("solid/bars-4", 187492, 492),
    ("solid/bars-arrow-down", 187984, 574),
    ("solid/bars-arrow-up", 188558, 555),
    ("solid/battery-0", 189113, 435),
    ("solid/battery-100", 189548, 546),
    ("solid/battery-50", 190094, 562),
    ("solid/beaker", 190656, 685),
    ("solid/bell", 191341, 469),
    ("solid/bell-alert", 191810, 752),
    ("solid/bell-slash", 192562, 626),
    ("solid/bell-snooze", 193188, 652),
    ("solid/bold", 193840, 403),
    ("solid/bolt", 194243, 370),
    ("solid/bolt-slash", 194613, 437),
    ("solid/book-open", 195050, 481),
    ("solid/bookmark", 195531, 356),
    ("solid/bookmark-slash", 195887, 402),
    ("solid/bookmark-square", 196289, 384),
    ("solid/briefcase", 196673, 885),
    ("solid/bug-ant", 197558, 1643),
    ("solid/building-library", 199201, 751),
    ("solid/building-office", 199952, 791),
    ("solid/building-office-2", 200743, 1186),
    ("solid/building-storefront", 201929, 880),
    ("solid/cake", 202809, 1177),
    ("solid/calculator", 203986, 2049),
    ("solid/calendar", 206035, 457),
    ("solid/calendar-date-range", 206492, 1459),
    ("solid/calendar-days", 207951, 1062),
    ("solid/camera", 209013, 676),
    ("solid/chart-bar", 209689, 591),
    ("solid/chart-bar-square", 210280, 518),
    ("solid/chart-pie", 210798, 448),
    ("solid/chat-bubble-bottom-center", 211246, 532),
    ("solid/chat-bubble-bottom-center-text", 211778, 664),
    ("solid/chat-bubble-left", 212442, 506),
    ("solid/chat-bubble-left-ellipsis", 212948, 688),
    ("solid/chat-bubble-left-right", 213636, 803),
    ("solid/chat-bubble-oval-left", 214439, 453),
    ("solid/chat-bubble-oval-left-ellipsis", 214892, 638),
    ("solid/check", 215530, 325),
    ("solid/check-badge", 215855, 762),
    ("solid/check-circle", 216617, 407),
    ("solid/chevron-double-down", 217024, 467),
    ("solid/chevron-double-left", 217491, 466),
    ("solid/chevron-double-right", 217957, 469),
    ("solid/chevron-double-up", 218426, 466),
    ("solid/chevron-down", 218892, 298),
    ("solid/chevron-left", 219190, 295),
    ("solid/chevron-right", 219485, 297),
    ("solid/chevron-up", 219782, 295),
    ("solid/chevron-up-down", 220077, 434),
    ("solid/circle-stack", 220511, 954),
    ("solid/clipboard", 221465, 453),
    ("solid/clipboard-document", 221918, 839),
    ("solid/clipboard-document-check", 222757, 792),
    ("solid/clipboard-document-list", 223549, 1216),
    ("solid/clock", 224765, 364),
    ("solid/cloud", 225129, 326),
    ("solid/cloud-arrow-down", 225455, 459),
    ("solid/cloud-arrow-up", 225914, 463),
    ("solid/code-bracket", 226377, 550),
    ("solid/code-bracket-square", 226927, 507),
    ("solid/cog", 227434, 2322),
    ("solid/cog-6-tooth", 229756, 1242),
    ("solid/cog-8-tooth", 230998, 1507),
    ("solid/command-line", 232505, 448),
    ("solid/computer-desktop", 232953, 508),
    ("solid/cpu-chip", 233461, 791),
    ("solid/credit-card", 234252, 436),
    ("solid/cube", 234688, 334),
    ("solid/cube-transparent", 235022, 1240),
    ("solid/currency-bangladeshi", 236262, 633),
    ("solid/currency-dollar", 236895, 1047),
    ("solid/currency-euro", 237942, 641),
    ("solid/currency-pound", 238583, 776),
    ("solid/currency-rupee", 239359, 559),
    ("solid/currency-yen", 239918, 535),
    ("solid/cursor-arrow-rays", 240453, 910),
    ("solid/cursor-arrow-ripple", 241363, 638),
    ("solid/device-phone-mobile", 242001, 628),
    ("solid/device-tablet", 242629, 548),
    ("solid/divide", 243177, 390),
    ("solid/document", 243567, 502),
    ("solid/document-arrow-down", 244069, 678),
    ("solid/document-arrow-up", 244747, 678),
    ("solid/document-chart-bar", 245425, 730),
    ("solid/document-check", 246155, 663),
    ("solid/document-currency-bangladeshi", 246818, 876),
    ("solid/document-currency-dollar", 247694, 1285),
    ("solid/document-currency-euro", 248979, 1114),
    ("solid/document-currency-pound", 250093, 941),
    ("solid/document-currency-rupee", 251034, 894),
    ("solid/document-currency-yen", 251928, 764),
    ("solid/document-duplicate", 252692, 648),
    ("solid/document-magnifying-glass", 253340, 732),
    ("solid/document-minus", 254072, 600),
    ("solid/document-plus", 254672, 661),
    ("solid/document-text", 255333, 675),
    ("solid/ellipsis-horizontal", 256008, 308),
    ("solid/ellipsis-horizontal-circle", 256316, 465),
    ("solid/ellipsis-vertical", 256781, 308),
    ("solid/envelope", 257089, 348),
    ("solid/envelope-open", 257437, 517),
    ("solid/equals", 257954, 345),
    ("solid/exclamation-circle", 258299, 403),
    ("solid/exclamation-triangle", 258702, 424),
    ("solid/eye", 259126, 485),
    ("solid/eye-dropper", 259611, 705),
    ("solid/eye-slash", 260316, 749),
    ("solid/face-frown", 261065, 887),
    ("solid/face-smile", 261952, 815),
    ("solid/film", 262767, 1377),
    ("solid/finger-print", 264144, 1066),
    ("solid/fire", 265210, 475),
    ("solid/flag", 265685, 496),
    ("solid/folder", 266181, 394),
    ("solid/folder-arrow-down", 266575, 459),
    ("solid/folder-minus", 267034, 373),
    ("solid/folder-open", 267407, 459),
    ("solid/folder-plus", 267866, 447),
    ("solid/forward", 268313, 370),
    ("solid/funnel", 268683, 501),
    ("solid/gif", 269184, 871),
    ("solid/gift", 270055, 591),
    ("solid/gift-top", 270646, 868),
    ("solid/globe-alt", 271514, 1229),
    ("solid/globe-americas", 272743, 802),
    ("solid/globe-asia-australia", 273545, 960),
    ("solid/globe-europe-africa", 274505, 956),
    ("solid/h1", 275461, 497),
    ("solid/h2", 275958, 759),
    ("solid/h3", 276717, 803),
    ("solid/hand-raised", 277520, 642),
    ("solid/hand-thumb-down", 278162, 885),
    ("solid/hand-thumb-up", 279047, 931),
    ("solid/hashtag", 279978, 582),
    ("solid/heart", 280560, 526),
    ("solid/home", 281086, 561),
    ("solid/home-modern", 281647, 612),
    ("solid/identification", 282259, 643),
    ("solid/inbox", 282902, 573),
    ("solid/inbox-arrow-down", 283475, 817),
    ("solid/inbox-stack", 284292, 860),
    ("solid/information-circle", 285152, 507),
    ("solid/italic", 285659, 357),
    ("solid/key", 286016, 542),
    ("solid/language", 286558, 904),
    ("solid/lifebuoy", 287462, 1206),
    ("solid/light-bulb", 288668, 879),
    ("solid/link", 289547, 644),
    ("solid/link-slash", 290191, 934),
    ("solid/list-bullet", 291125, 595),
    ("solid/lock-closed", 291720, 361),
    ("solid/lock-open", 292081, 332),
    ("solid/magnifying-glass", 292413, 347),
    ("solid/magnifying-glass-circle", 292760, 482),
    ("solid/magnifying-glass-minus", 293242, 420),
    ("solid/magnifying-glass-plus", 293662, 496),
    ("solid/map", 294158, 613),
    ("solid/map-pin", 294771, 495),
    ("solid/megaphone", 295266, 690),
    ("solid/microphone", 295956, 441),
    ("solid/minus", 296397, 257),
    ("solid/minus-circle", 296654, 333),
    ("solid/minus-small", 296987, 257),
    ("solid/moon", 297244, 409),
    ("solid/musical-note", 297653, 498),
    ("solid/newspaper", 298151, 746),
    ("solid/no-symbol", 298897, 423),
    ("solid/numbered-list", 299320, 1010),
    ("solid/paint-brush", 300330, 648),
    ("solid/paper-airplane", 300978, 338),
    ("solid/paper-clip", 301316, 559),
    ("solid/pause", 301875, 396),
    ("solid/pause-circle", 302271, 484),
    ("solid/pencil", 302755, 390),
    ("solid/pencil-square", 303145, 596),
    ("solid/percent-badge", 303741, 843),
    ("solid/phone", 304584, 512),
    ("solid/phone-arrow-down-left", 305096, 720),
    ("solid/phone-arrow-up-right", 305816, 721),
    ("solid/phone-x-mark", 306537, 707),
    ("solid/photo", 307244, 540),
    ("solid/play", 307784, 316),
    ("solid/play-circle", 308100, 405),
    ("solid/play-pause", 308505, 489),
    ("solid/plus", 308994, 329),
    ("solid/plus-circle", 309323, 400),
    ("solid/plus-small", 309723, 321),
    ("solid/power", 310044, 452),
    ("solid/presentation-chart-bar", 310496, 580),
    ("solid/presentation-chart-line", 311076, 619),
    ("solid/printer", 311695, 1011),
    ("solid/puzzle-piece", 312706, 1291),
    ("solid/qr-code", 313997, 1838),
    ("solid/question-mark-circle", 315835, 624),
    ("solid/queue-list", 316459, 416),
    ("solid/radio", 316875, 2656),
    ("solid/receipt-percent", 319531, 619),
    ("solid/receipt-refund", 320150, 636),
    ("solid/rectangle-group", 320786, 621),
    ("solid/rectangle-stack", 321407, 450),
    ("solid/rocket-launch", 321857, 685),
    ("solid/rss", 322542, 549),
    ("solid/scale", 323091, 824),
    ("solid/scissors", 323915, 924),
    ("solid/server", 324839, 499),
    ("solid/server-stack", 325338, 622),
    ("solid/share", 325960, 347),
    ("solid/shield-check", 326307, 606),
    ("solid/shield-exclamation", 326913, 660),
    ("solid/shopping-bag", 327573, 505),
    ("solid/shopping-cart", 328078, 571),
    ("solid/signal", 328649, 947),
    ("solid/signal-slash", 329596, 1073),
    ("solid/slash", 330669, 279),
    ("solid/sparkles", 330948, 1109),
    ("solid/speaker-wave", 332057, 624),
    ("solid/speaker-x-mark", 332681, 542),
    ("solid/square-2-stack", 333223, 320),
    ("solid/square-3-stack-3d", 333543, 634),
    ("solid/squares-2x2", 334177, 500),
    ("solid/squares-plus", 334677, 516),
    ("solid/star", 335193, 469),
    ("solid/stop", 335662, 257),
    ("solid/stop-circle", 335919, 433),
    ("solid/strikethrough", 336352, 958),
    ("solid/sun", 337310, 821),
    ("solid/swatch", 338131, 622),
    ("solid/table-cells", 338753, 1079),
    ("solid/tag", 339832, 434),
    ("solid/ticket", 340266, 872),
    ("solid/trash", 341138, 774),
    ("solid/trophy", 341912, 965),
    ("solid/truck", 342877, 631),
    ("solid/tv", 343508, 550),
    ("solid/underline", 344058, 402),
    ("solid/user", 344460, 367),
    ("solid/user-circle", 344827, 537),
    ("solid/user-group", 345364, 818),
    ("solid/user-minus", 346182, 445),
    ("solid/user-plus", 346627, 499),
    ("solid/users", 347126, 599),
    ("solid/variable", 347725, 1007),
    ("solid/video-camera", 348732, 326),
    ("solid/video-camera-slash", 349058, 451),
    ("solid/view-columns", 349509, 351),
    ("solid/viewfinder-circle", 349860, 575),
    ("solid/wallet", 350435, 523),
    ("solid/wifi", 350958, 793),
    ("solid/window", 351751, 642),
    ("solid/wrench", 352393, 620),
    ("solid/wrench-screwdriver", 353013, 1132),
    ("solid/x-circle", 354145, 465),
    ("solid/x-mark", 354610, 379),
    ("solid-20/academic-cap", 354989, 1069),
    ("solid-20/adjustments-horizontal", 356058, 631),
    ("solid-20/adjustments-vertical", 356689, 632),
    ("solid-20/archive-box", 357321, 393),
    ("solid-20/archive-box-arrow-down", 357714, 493),
    ("solid-20/archive-box-x-mark", 358207, 538),
    ("solid-20/arrow-down", 358745, 346),
    ("solid-20/arrow-down-circle", 359091, 359),
    ("solid-20/arrow-down-left", 359450, 330),
    ("solid-20/arrow-down-on-square", 359780, 419),
    ("solid-20/arrow-down-on-square-stack", 360199, 613),
    ("solid-20/arrow-down-right", 360812, 276),
    ("solid-20/arrow-down-tray", 361088, 486),
    ("solid-20/arrow-left", 361574, 347),
    ("solid-20/arrow-left-circle", 361921, 360),
    ("solid-20/arrow-left-end-on-rectangle", 362281, 672),
    ("solid-20/arrow-left-on-rectangle", 362953, 672),
    ("solid-20/arrow-left-start-on-rectangle", 363625, 673),
    ("solid-20/arrow-long-down", 364298, 338),
    ("solid-20/arrow-long-left", 364636, 340),
    ("solid-20/arrow-long-right", 364976, 339),
    ("solid-20/arrow-long-up", 365315, 340),
    ("solid-20/arrow-path", 365655, 573),
    ("solid-20/arrow-path-rounded-square", 366228, 1032),
    ("solid-20/arrow-right", 367260, 346),
    ("solid-20/arrow-right-circle", 367606, 360),
    ("solid-20/arrow-right-end-on-rectangle", 367966, 670),
    ("solid-20/arrow-right-on-rectangle", 368636, 669),
    ("solid-20/arrow-right-start-on-rectangle", 369305, 669),
    ("solid-20/arrow-small-down", 369974, 345),
    ("solid-20/arrow-small-left", 370319, 347),
    ("solid-20/arrow-small-right", 370666, 345),
    ("solid-20/arrow-small-up", 371011, 347),
    ("solid-20/arrow-top-right-on-square", 371358, 609),
    ("solid-20/arrow-trending-down", 371967, 497),
    ("solid-20/arrow-trending-up", 372464, 502),
    ("solid-20/arrow-turn-down-left", 372966, 379),
    ("solid-20/arrow-turn-down-right", 373345, 376),
    ("solid-20/arrow-turn-left-down", 373721, 377),
    ("solid-20/arrow-turn-left-up", 374098, 381),
    ("solid-20/arrow-turn-right-down", 374479, 376),
    ("solid-20/arrow-turn-right-up", 374855, 379),
    ("solid-20/arrow-turn-up-left", 375234, 378),
    ("solid-20/arrow-turn-up-right", 375612, 378),
    ("solid-20/arrow-up", 375990, 347),
    ("solid-20/arrow-up-circle", 376337, 359),
    ("solid-20/arrow-up-left", 376696, 331),
    ("solid-20/arrow-up-on-square", 377027, 450),
    ("solid-20/arrow-up-on-square-stack", 377477, 592),
    ("solid-20/arrow-up-right", 378069, 334),
    ("solid-20/arrow-up-tray", 378403, 487),
    ("solid-20/arrow-uturn-down", 378890, 425),
    ("solid-20/arrow-uturn-left", 379315, 423),
    ("solid-20/arrow-uturn-right", 379738, 425),
    ("solid-20/arrow-uturn-up", 380163, 425),
    ("solid-20/arrows-pointing-in", 380588, 672),
    ("solid-20/arrows-pointing-out", 381260, 677),
    ("solid-20/arrows-right-left", 381937, 504),
    ("solid-20/arrows-up-down", 382441, 502),
    ("solid-20/at-symbol", 382943, 392),
    ("solid-20/backspace", 383335, 509),
    ("solid-20/backward", 383844, 397),
    ("solid-20/banknotes", 384241, 528),
    ("solid-20/bars-2", 384769, 337),
    ("solid-20/bars-3", 385106, 412),
    ("solid-20/bars-3-bottom-left", 385518, 411),
    ("solid-20/bars-3-bottom-right", 385929, 411),
    ("solid-20/bars-3-center-left", 386340, 411),
    ("solid-20/bars-4", 386751, 499),
    ("solid-20/bars-arrow-down", 387250, 572),
    ("solid-20/bars-arrow-up", 387822, 567),
    ("solid-20/battery-0", 388389, 471),
    ("solid-20/battery-100", 388860, 595),
    ("solid-20/battery-50", 389455, 593),
    ("solid-20/beaker", 390048, 668),
    ("solid-20/bell", 390716, 453),
    ("solid-20/bell-alert", 391169, 720),
    ("solid-20/bell-slash", 391889, 537),
    ("solid-20/bell-snooze", 392426, 595),
    ("solid-20/bold", 393021, 347),
    ("solid-20/bolt", 393368, 300),
    ("solid-20/bolt-slash", 393668, 568),
    ("solid-20/book-open", 394236, 479),
    ("solid-20/bookmark", 394715, 376),
    ("solid-20/bookmark-slash", 395091, 378),
    ("solid-20/bookmark-square", 395469, 393),
    ("solid-20/briefcase", 395862, 887),
    ("solid-20/bug-ant", 396749, 1629),
    ("solid-20/building-library", 398378, 540),
    ("solid-20/building-office", 398918, 731),
    ("solid-20/building-office-2", 399649, 1021),
    ("solid-20/building-storefront", 400670, 602),
    ("solid-20/cake", 401272, 1079),
    ("solid-20/calculator", 402351, 2107),
    ("solid-20/calendar", 404458, 507),
    ("solid-20/calendar-date-range", 404965, 1412),
    ("solid-20/calendar-days", 406377, 1784),
    ("solid-20/camera", 408161, 434),
    ("solid-20/chart-bar", 408595, 451),
    ("solid-20/chart-bar-square", 409046, 553),
    ("solid-20/chart-pie", 409599, 391),
    ("solid-20/chat-bubble-bottom-center", 409990, 528),
    ("solid-20/chat-bubble-bottom-center-text", 410518, 626),
    ("solid-20/chat-bubble-left", 411144, 493),
    ("solid-20/chat-bubble-left-ellipsis", 411637, 584),
    ("solid-20/chat-bubble-left-right", 412221, 784),
    ("solid-20/chat-bubble-oval-left", 413005, 376),
    ("solid-20/chat-bubble-oval-left-ellipsis", 413381, 477),
    ("solid-20/check", 413858, 329),
    ("solid-20/check-badge", 414187, 474),
    ("solid-20/check-circle", 414661, 340),
    ("solid-20/chevron-double-down", 415001, 414),
    ("solid-20/chevron-double-left", 415415, 413),
    ("solid-20/chevron-double-right", 415828, 416),
    ("solid-20/chevron-double-up", 416244, 416),
    ("solid-20/chevron-down", 416660, 316),
    ("solid-20/chevron-left", 416976, 316),
    ("solid-20/chevron-right", 417292, 316),
    ("solid-20/chevron-up", 417608, 298),
    ("solid-20/chevron-up-down", 417906, 417),
    ("solid-20/circle-stack", 418323, 566),
    ("solid-20/clipboard", 418889, 486),
    ("solid-20/clipboard-document", 419375, 626),
    ("solid-20/clipboard-document-check", 420001, 682),
    ("solid-20/clipboard-document-list", 420683, 718),
    ("solid-20/clock", 421401, 297),
    ("solid-20/cloud", 421698, 276),
    ("solid-20/cloud-arrow-down", 421974, 428),
    ("solid-20/cloud-arrow-up", 422402, 428),
    ("solid-20/code-bracket", 422830, 548),
    ("solid-20/code-bracket-square", 423378, 538),
    ("solid-20/cog", 423916, 1778),
    ("solid-20/cog-6-tooth", 425694, 823),
    ("solid-20/cog-8-tooth", 426517, 997),
    ("solid-20/command-line", 427514, 507),
    ("solid-20/computer-desktop", 428021, 526),
    ("solid-20/cpu-chip", 428547, 825),
    ("solid-20/credit-card", 429372, 440),
    ("solid-20/cube", 429812, 351),
    ("solid-20/cube-transparent", 430163, 1210),
    ("solid-20/currency-bangladeshi", 431373, 554),
    ("solid-20/currency-dollar", 431927, 1125),
    ("solid-20/currency-euro", 433052, 738),
    ("solid-20/currency-pound", 433790, 687),
    ("solid-20/currency-rupee", 434477, 533),
    ("solid-20/currency-yen", 435010, 467),
    ("solid-20/cursor-arrow-rays", 435477, 823),
    ("solid-20/cursor-arrow-ripple", 436300, 558),
    ("solid-20/device-phone-mobile", 436858, 502),
    ("solid-20/device-tablet", 437360, 412),
    ("solid-20/divide", 437772, 323),
    ("solid-20/document", 438095, 287),
    ("solid-20/document-arrow-down", 438382, 480),
    ("solid-20/document-arrow-up", 438862, 483),
    ("solid-20/document-chart-bar", 439345, 535),
    ("solid-20/document-check", 439880, 449),
    ("solid-20/document-currency-bangladeshi", 440329, 647),
    ("solid-20/document-currency-dollar", 440976, 1091),
    ("solid-20/document-currency-euro", 442067, 845),
    ("solid-20/document-currency-pound", 442912, 558),
    ("solid-20/document-currency-rupee", 443470, 640),
    ("solid-20/document-currency-yen", 444110, 574),
    ("solid-20/document-duplicate", 444684, 482),
    ("solid-20/document-magnifying-glass", 445166, 475),
    ("solid-20/document-minus", 445641, 384),
    ("solid-20/document-plus", 446025, 463),
    ("solid-20/document-text", 446488, 435),
    ("solid-20/ellipsis-horizontal", 446923, 274),
    ("solid-20/ellipsis-horizontal-circle", 447197, 318),
    ("solid-20/ellipsis-vertical", 447515, 275),
    ("solid-20/envelope", 447790, 338),
    ("solid-20/envelope-open", 448128, 463),
    ("solid-20/equals", 448591, 257),
    ("solid-20/exclamation-circle", 448848, 325),
    ("solid-20/exclamation-triangle", 449173, 425),
    ("solid-20/eye", 449598, 452),
    ("solid-20/eye-dropper", 450050, 767),
    ("solid-20/eye-slash", 450817, 659),
    ("solid-20/face-frown", 451476, 472),
    ("solid-20/face-smile", 451948, 455),
    ("solid-20/film", 452403, 1337),
    ("solid-20/finger-print", 453740, 1057),
    ("solid-20/fire", 454797, 614),
    ("solid-20/flag", 455411, 417),
    ("solid-20/folder", 455828, 461),
    ("solid-20/folder-arrow-down", 456289, 525),
    ("solid-20/folder-minus", 456814, 430),
    ("solid-20/folder-open", 457244, 466),
    ("solid-20/folder-plus", 457710, 511),
    ("solid-20/forward", 458221, 396),
    ("solid-20/funnel", 458617, 493),
    ("solid-20/gif", 459110, 924),
    ("solid-20/gift", 460034, 565),
    ("solid-20/gift-top", 460599, 884),
    ("solid-20/globe-alt", 461483, 1307),
    ("solid-20/globe-americas", 462790, 662),
    ("solid-20/globe-asia-australia", 463452, 779),
    ("solid-20/globe-europe-africa", 464231, 706),
    ("solid-20/h1", 464937, 454),
    ("solid-20/h2", 465391, 742),
    ("solid-20/h3", 466133, 783),
    ("solid-20/hand-raised", 466916, 361),
    ("solid-20/hand-thumb-down", 467277, 603),
    ("solid-20/hand-thumb-up", 467880, 592),
    ("solid-20/hashtag", 468472, 554),
    ("solid-20/heart", 469026, 428),
    ("solid-20/home", 469454, 364),
    ("solid-20/home-modern", 469818, 585),
    ("solid-20/identification", 470403, 640),
    ("solid-20/inbox", 471043, 591),
    ("solid-20/inbox-arrow-down", 471634, 781),
    ("solid-20/inbox-stack", 472415, 809),
    ("solid-20/information-circle", 473224, 430),
    ("solid-20/italic", 473654, 339),
    ("solid-20/key", 473993, 421),
    ("solid-20/language", 474414, 880),
    ("solid-20/lifebuoy", 475294, 966),
    ("solid-20/light-bulb", 476260, 439),
    ("solid-20/link", 476699, 537),
    ("solid-20/link-slash", 477236, 767),
    ("solid-20/list-bullet", 478003, 658),
    ("solid-20/lock-closed", 478661, 332),
    ("solid-20/lock-open", 478993, 351),
    ("solid-20/magnifying-glass", 479344, 317),
    ("solid-20/magnifying-glass-circle", 479661, 367),
    ("solid-20/magnifying-glass-minus", 480028, 391),
    ("solid-20/magnifying-glass-plus", 480419, 468),
    ("solid-20/map", 480887, 550),
    ("solid-20/map-pin", 481437, 570),
    ("solid-20/megaphone", 482007, 648),
    ("solid-20/microphone", 482655, 397),
    ("solid-20/minus", 483052, 256),
    ("solid-20/minus-circle", 483308, 277),
    ("solid-20/minus-small", 483585, 200),
    ("solid-20/moon", 483785, 307),
    ("solid-20/musical-note", 484092, 500),
    ("solid-20/newspaper", 484592, 588),
    ("solid-20/no-symbol", 485180, 343),
    ("solid-20/numbered-list", 485523, 843),
    ("solid-20/paint-brush", 486366, 435),
    ("solid-20/paper-airplane", 486801, 389),
    ("solid-20/paper-clip", 487190, 501),
    ("solid-20/pause", 487691, 360),
    ("solid-20/pause-circle", 488051, 426),
    ("solid-20/pencil", 488477, 285),
    ("solid-20/pencil-square", 488762, 537),
    ("solid-20/percent-badge", 489299, 525),
    ("solid-20/phone", 489824, 557),
    ("solid-20/phone-arrow-down-left", 490381, 654),
    ("solid-20/phone-arrow-up-right", 491035, 652),
    ("solid-20/phone-x-mark", 491687, 735),
    ("solid-20/photo", 492422, 521),
    ("solid-20/play", 492943, 246),
    ("solid-20/play-circle", 493189, 340),
    ("solid-20/play-pause", 493529, 470),
    ("solid-20/plus", 493999, 266),
    ("solid-20/plus-circle", 494265, 342),
    ("solid-20/plus-small", 494607, 266),
    ("solid-20/power", 494873, 371),
    ("solid-20/presentation-chart-bar", 495244, 670),
    ("solid-20/presentation-chart-line", 495914, 689),
    ("solid-20/printer", 496603, 748),
    ("solid-20/puzzle-piece", 497351, 1224),
    ("solid-20/qr-code", 498575, 1511),
    ("solid-20/question-mark-circle", 500086, 391),
    ("solid-20/queue-list", 500477, 395),
    ("solid-20/radio", 500872, 1893),
    ("solid-20/receipt-percent", 502765, 537),
    ("solid-20/receipt-refund", 503302, 602),
    ("solid-20/rectangle-group", 503904, 485),
    ("solid-20/rectangle-stack", 504389, 496),
    ("solid-20/rocket-launch", 504885, 709),
    ("solid-20/rss", 505594, 483),
    ("solid-20/scale", 506077, 970),
    ("solid-20/scissors", 507047, 793),
    ("solid-20/server", 507840, 588),
    ("solid-20/server-stack", 508428, 912),
    ("solid-20/share", 509340, 318),
    ("solid-20/shield-check", 509658, 570),
    ("solid-20/shield-exclamation", 510228, 555),
    ("solid-20/shopping-bag", 510783, 493),
    ("solid-20/shopping-cart", 511276, 573),
    ("solid-20/signal", 511849, 625),
    ("solid-20/signal-slash", 512474, 721),
    ("solid-20/slash", 513195, 290),
    ("solid-20/sparkles", 513485, 890),
    ("solid-20/speaker-wave", 514375, 540),
    ("solid-20/speaker-x-mark", 514915, 537),
    ("solid-20/square-2-stack", 515452, 410),
    ("solid-20/square-3-stack-3d", 515862, 633),
    ("solid-20/squares-2x2", 516495, 661),
    ("solid-20/squares-plus", 517156, 615),
    ("solid-20/star", 517771, 466),
    ("solid-20/stop", 518237, 264),
    ("solid-20/stop-circle", 518501, 325),
    ("solid-20/strikethrough", 518826, 902),
    ("solid-20/sun", 519728, 795),
    ("solid-20/swatch", 520523, 457),
    ("solid-20/table-cells", 520980, 992),
    ("solid-20/tag", 521972, 371),
    ("solid-20/ticket", 522343, 655),
    ("solid-20/trash", 522998, 704),
    ("solid-20/trophy", 523702, 899),
    ("solid-20/truck", 524601, 614),
    ("solid-20/tv", 525215, 399),
    ("solid-20/underline", 525614, 375),
    ("solid-20/user", 525989, 323),
    ("solid-20/user-circle", 526312, 376),
    ("solid-20/user-group", 526688, 652),
    ("solid-20/user-minus", 527340, 382),
    ("solid-20/user-plus", 527722, 434),
    ("solid-20/users", 528156, 516),
    ("solid-20/variable", 528672, 993),
    ("solid-20/video-camera", 529665, 375),
    ("solid-20/video-camera-slash", 530040, 436),
    ("solid-20/view-columns", 530476, 302),
    ("solid-20/viewfinder-circle", 530778, 584),
    ("solid-20/wallet", 531362, 541),
    ("solid-20/wifi", 531903, 1001),
    ("solid-20/window", 532904, 677),
    ("solid-20/wrench", 533581, 551),
    ("solid-20/wrench-screwdriver", 534132, 936),
    ("solid-20/x-circle", 535068, 397),
    ("solid-20/x-mark", 535465, 320),
];

/// Distinct icon names (sorted; metadata only).
pub const NAMES: &[&str] = &[
    "academic-cap",
    "adjustments-horizontal",
    "adjustments-vertical",
    "archive-box",
    "archive-box-arrow-down",
    "archive-box-x-mark",
    "arrow-down",
    "arrow-down-circle",
    "arrow-down-left",
    "arrow-down-on-square",
    "arrow-down-on-square-stack",
    "arrow-down-right",
    "arrow-down-tray",
    "arrow-left",
    "arrow-left-circle",
    "arrow-left-end-on-rectangle",
    "arrow-left-on-rectangle",
    "arrow-left-start-on-rectangle",
    "arrow-long-down",
    "arrow-long-left",
    "arrow-long-right",
    "arrow-long-up",
    "arrow-path",
    "arrow-path-rounded-square",
    "arrow-right",
    "arrow-right-circle",
    "arrow-right-end-on-rectangle",
    "arrow-right-on-rectangle",
    "arrow-right-start-on-rectangle",
    "arrow-small-down",
    "arrow-small-left",
    "arrow-small-right",
    "arrow-small-up",
    "arrow-top-right-on-square",
    "arrow-trending-down",
    "arrow-trending-up",
    "arrow-turn-down-left",
    "arrow-turn-down-right",
    "arrow-turn-left-down",
    "arrow-turn-left-up",
    "arrow-turn-right-down",
    "arrow-turn-right-up",
    "arrow-turn-up-left",
    "arrow-turn-up-right",
    "arrow-up",
    "arrow-up-circle",
    "arrow-up-left",
    "arrow-up-on-square",
    "arrow-up-on-square-stack",
    "arrow-up-right",
    "arrow-up-tray",
    "arrow-uturn-down",
    "arrow-uturn-left",
    "arrow-uturn-right",
    "arrow-uturn-up",
    "arrows-pointing-in",
    "arrows-pointing-out",
    "arrows-right-left",
    "arrows-up-down",
    "at-symbol",
    "backspace",
    "backward",
    "banknotes",
    "bars-2",
    "bars-3",
    "bars-3-bottom-left",
    "bars-3-bottom-right",
    "bars-3-center-left",
    "bars-4",
    "bars-arrow-down",
    "bars-arrow-up",
    "battery-0",
    "battery-100",
    "battery-50",
    "beaker",
    "bell",
    "bell-alert",
    "bell-slash",
    "bell-snooze",
    "bold",
    "bolt",
    "bolt-slash",
    "book-open",
    "bookmark",
    "bookmark-slash",
    "bookmark-square",
    "briefcase",
    "bug-ant",
    "building-library",
    "building-office",
    "building-office-2",
    "building-storefront",
    "cake",
    "calculator",
    "calendar",
    "calendar-date-range",
    "calendar-days",
    "camera",
    "chart-bar",
    "chart-bar-square",
    "chart-pie",
    "chat-bubble-bottom-center",
    "chat-bubble-bottom-center-text",
    "chat-bubble-left",
    "chat-bubble-left-ellipsis",
    "chat-bubble-left-right",
    "chat-bubble-oval-left",
    "chat-bubble-oval-left-ellipsis",
    "check",
    "check-badge",
    "check-circle",
    "chevron-double-down",
    "chevron-double-left",
    "chevron-double-right",
    "chevron-double-up",
    "chevron-down",
    "chevron-left",
    "chevron-right",
    "chevron-up",
    "chevron-up-down",
    "circle-stack",
    "clipboard",
    "clipboard-document",
    "clipboard-document-check",
    "clipboard-document-list",
    "clock",
    "cloud",
    "cloud-arrow-down",
    "cloud-arrow-up",
    "code-bracket",
    "code-bracket-square",
    "cog",
    "cog-6-tooth",
    "cog-8-tooth",
    "command-line",
    "computer-desktop",
    "cpu-chip",
    "credit-card",
    "cube",
    "cube-transparent",
    "currency-bangladeshi",
    "currency-dollar",
    "currency-euro",
    "currency-pound",
    "currency-rupee",
    "currency-yen",
    "cursor-arrow-rays",
    "cursor-arrow-ripple",
    "device-phone-mobile",
    "device-tablet",
    "divide",
    "document",
    "document-arrow-down",
    "document-arrow-up",
    "document-chart-bar",
    "document-check",
    "document-currency-bangladeshi",
    "document-currency-dollar",
    "document-currency-euro",
    "document-currency-pound",
    "document-currency-rupee",
    "document-currency-yen",
    "document-duplicate",
    "document-magnifying-glass",
    "document-minus",
    "document-plus",
    "document-text",
    "ellipsis-horizontal",
    "ellipsis-horizontal-circle",
    "ellipsis-vertical",
    "envelope",
    "envelope-open",
    "equals",
    "exclamation-circle",
    "exclamation-triangle",
    "eye",
    "eye-dropper",
    "eye-slash",
    "face-frown",
    "face-smile",
    "film",
    "finger-print",
    "fire",
    "flag",
    "folder",
    "folder-arrow-down",
    "folder-minus",
    "folder-open",
    "folder-plus",
    "forward",
    "funnel",
    "gif",
    "gift",
    "gift-top",
    "globe-alt",
    "globe-americas",
    "globe-asia-australia",
    "globe-europe-africa",
    "h1",
    "h2",
    "h3",
    "hand-raised",
    "hand-thumb-down",
    "hand-thumb-up",
    "hashtag",
    "heart",
    "home",
    "home-modern",
    "identification",
    "inbox",
    "inbox-arrow-down",
    "inbox-stack",
    "information-circle",
    "italic",
    "key",
    "language",
    "lifebuoy",
    "light-bulb",
    "link",
    "link-slash",
    "list-bullet",
    "lock-closed",
    "lock-open",
    "magnifying-glass",
    "magnifying-glass-circle",
    "magnifying-glass-minus",
    "magnifying-glass-plus",
    "map",
    "map-pin",
    "megaphone",
    "microphone",
    "minus",
    "minus-circle",
    "minus-small",
    "moon",
    "musical-note",
    "newspaper",
    "no-symbol",
    "numbered-list",
    "paint-brush",
    "paper-airplane",
    "paper-clip",
    "pause",
    "pause-circle",
    "pencil",
    "pencil-square",
    "percent-badge",
    "phone",
    "phone-arrow-down-left",
    "phone-arrow-up-right",
    "phone-x-mark",
    "photo",
    "play",
    "play-circle",
    "play-pause",
    "plus",
    "plus-circle",
    "plus-small",
    "power",
    "presentation-chart-bar",
    "presentation-chart-line",
    "printer",
    "puzzle-piece",
    "qr-code",
    "question-mark-circle",
    "queue-list",
    "radio",
    "receipt-percent",
    "receipt-refund",
    "rectangle-group",
    "rectangle-stack",
    "rocket-launch",
    "rss",
    "scale",
    "scissors",
    "server",
    "server-stack",
    "share",
    "shield-check",
    "shield-exclamation",
    "shopping-bag",
    "shopping-cart",
    "signal",
    "signal-slash",
    "slash",
    "sparkles",
    "speaker-wave",
    "speaker-x-mark",
    "square-2-stack",
    "square-3-stack-3d",
    "squares-2x2",
    "squares-plus",
    "star",
    "stop",
    "stop-circle",
    "strikethrough",
    "sun",
    "swatch",
    "table-cells",
    "tag",
    "ticket",
    "trash",
    "trophy",
    "truck",
    "tv",
    "underline",
    "user",
    "user-circle",
    "user-group",
    "user-minus",
    "user-plus",
    "users",
    "variable",
    "video-camera",
    "video-camera-slash",
    "view-columns",
    "viewfinder-circle",
    "wallet",
    "wifi",
    "window",
    "wrench",
    "wrench-screwdriver",
    "x-circle",
    "x-mark",
];

pub const META: super::IconPackMeta = super::IconPackMeta {
    pack: super::IconPack::Heroicons,
    upstream: "https://github.com/tailwindlabs/heroicons",
    license_id: "MIT",
    icon_count: 972,
    styles: &["outline", "solid", "solid-20"],
};

pub const AcademicCap: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "academic-cap", "outline"));
pub const AdjustmentsHorizontal: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "adjustments-horizontal", "outline"));
pub const AdjustmentsVertical: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "adjustments-vertical", "outline"));
pub const ArchiveBox: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "archive-box", "outline"));
pub const ArchiveBoxArrowDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "archive-box-arrow-down", "outline"));
pub const ArchiveBoxXMark: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "archive-box-x-mark", "outline"));
pub const ArrowDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down", "outline"));
pub const ArrowDownCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-circle", "outline"));
pub const ArrowDownLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-left", "outline"));
pub const ArrowDownOnSquare: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-on-square", "outline"));
pub const ArrowDownOnSquareStack: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-on-square-stack", "outline"));
pub const ArrowDownRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-right", "outline"));
pub const ArrowDownTray: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-tray", "outline"));
pub const ArrowLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left", "outline"));
pub const ArrowLeftCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left-circle", "outline"));
pub const ArrowLeftEndOnRectangle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left-end-on-rectangle", "outline"));
pub const ArrowLeftOnRectangle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left-on-rectangle", "outline"));
pub const ArrowLeftStartOnRectangle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left-start-on-rectangle", "outline"));
pub const ArrowLongDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-long-down", "outline"));
pub const ArrowLongLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-long-left", "outline"));
pub const ArrowLongRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-long-right", "outline"));
pub const ArrowLongUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-long-up", "outline"));
pub const ArrowPath: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-path", "outline"));
pub const ArrowPathRoundedSquare: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-path-rounded-square", "outline"));
pub const ArrowRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right", "outline"));
pub const ArrowRightCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right-circle", "outline"));
pub const ArrowRightEndOnRectangle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right-end-on-rectangle", "outline"));
pub const ArrowRightOnRectangle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right-on-rectangle", "outline"));
pub const ArrowRightStartOnRectangle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right-start-on-rectangle", "outline"));
pub const ArrowSmallDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-small-down", "outline"));
pub const ArrowSmallLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-small-left", "outline"));
pub const ArrowSmallRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-small-right", "outline"));
pub const ArrowSmallUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-small-up", "outline"));
pub const ArrowTopRightOnSquare: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-top-right-on-square", "outline"));
pub const ArrowTrendingDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-trending-down", "outline"));
pub const ArrowTrendingUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-trending-up", "outline"));
pub const ArrowTurnDownLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-down-left", "outline"));
pub const ArrowTurnDownRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-down-right", "outline"));
pub const ArrowTurnLeftDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-left-down", "outline"));
pub const ArrowTurnLeftUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-left-up", "outline"));
pub const ArrowTurnRightDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-right-down", "outline"));
pub const ArrowTurnRightUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-right-up", "outline"));
pub const ArrowTurnUpLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-up-left", "outline"));
pub const ArrowTurnUpRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-up-right", "outline"));
pub const ArrowUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up", "outline"));
pub const ArrowUpCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-circle", "outline"));
pub const ArrowUpLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-left", "outline"));
pub const ArrowUpOnSquare: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-on-square", "outline"));
pub const ArrowUpOnSquareStack: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-on-square-stack", "outline"));
pub const ArrowUpRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-right", "outline"));
pub const ArrowUpTray: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-tray", "outline"));
pub const ArrowUturnDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-uturn-down", "outline"));
pub const ArrowUturnLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-uturn-left", "outline"));
pub const ArrowUturnRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-uturn-right", "outline"));
pub const ArrowUturnUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-uturn-up", "outline"));
pub const ArrowsPointingIn: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrows-pointing-in", "outline"));
pub const ArrowsPointingOut: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrows-pointing-out", "outline"));
pub const ArrowsRightLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrows-right-left", "outline"));
pub const ArrowsUpDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrows-up-down", "outline"));
pub const AtSymbol: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "at-symbol", "outline"));
pub const Backspace: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "backspace", "outline"));
pub const Backward: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "backward", "outline"));
pub const Banknotes: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "banknotes", "outline"));
pub const Bars2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-2", "outline"));
pub const Bars3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-3", "outline"));
pub const Bars3BottomLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-3-bottom-left", "outline"));
pub const Bars3BottomRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-3-bottom-right", "outline"));
pub const Bars3CenterLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-3-center-left", "outline"));
pub const Bars4: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-4", "outline"));
pub const BarsArrowDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-arrow-down", "outline"));
pub const BarsArrowUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-arrow-up", "outline"));
pub const Battery0: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "battery-0", "outline"));
pub const Battery100: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "battery-100", "outline"));
pub const Battery50: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "battery-50", "outline"));
pub const Beaker: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "beaker", "outline"));
pub const Bell: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bell", "outline"));
pub const BellAlert: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bell-alert", "outline"));
pub const BellSlash: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bell-slash", "outline"));
pub const BellSnooze: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bell-snooze", "outline"));
pub const Bold: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bold", "outline"));
pub const Bolt: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bolt", "outline"));
pub const BoltSlash: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bolt-slash", "outline"));
pub const BookOpen: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "book-open", "outline"));
pub const Bookmark: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bookmark", "outline"));
pub const BookmarkSlash: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bookmark-slash", "outline"));
pub const BookmarkSquare: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bookmark-square", "outline"));
pub const Briefcase: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "briefcase", "outline"));
pub const BugAnt: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bug-ant", "outline"));
pub const BuildingLibrary: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "building-library", "outline"));
pub const BuildingOffice: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "building-office", "outline"));
pub const BuildingOffice2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "building-office-2", "outline"));
pub const BuildingStorefront: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "building-storefront", "outline"));
pub const Cake: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cake", "outline"));
pub const Calculator: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "calculator", "outline"));
pub const Calendar: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "calendar", "outline"));
pub const CalendarDateRange: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "calendar-date-range", "outline"));
pub const CalendarDays: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "calendar-days", "outline"));
pub const Camera: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "camera", "outline"));
pub const ChartBar: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chart-bar", "outline"));
pub const ChartBarSquare: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chart-bar-square", "outline"));
pub const ChartPie: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chart-pie", "outline"));
pub const ChatBubbleBottomCenter: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-bottom-center", "outline"));
pub const ChatBubbleBottomCenterText: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-bottom-center-text", "outline"));
pub const ChatBubbleLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-left", "outline"));
pub const ChatBubbleLeftEllipsis: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-left-ellipsis", "outline"));
pub const ChatBubbleLeftRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-left-right", "outline"));
pub const ChatBubbleOvalLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-oval-left", "outline"));
pub const ChatBubbleOvalLeftEllipsis: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-oval-left-ellipsis", "outline"));
pub const Check: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "check", "outline"));
pub const CheckBadge: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "check-badge", "outline"));
pub const CheckCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "check-circle", "outline"));
pub const ChevronDoubleDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-double-down", "outline"));
pub const ChevronDoubleLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-double-left", "outline"));
pub const ChevronDoubleRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-double-right", "outline"));
pub const ChevronDoubleUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-double-up", "outline"));
pub const ChevronDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-down", "outline"));
pub const ChevronLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-left", "outline"));
pub const ChevronRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-right", "outline"));
pub const ChevronUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-up", "outline"));
pub const ChevronUpDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-up-down", "outline"));
pub const CircleStack: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "circle-stack", "outline"));
pub const Clipboard: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clipboard", "outline"));
pub const ClipboardDocument: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clipboard-document", "outline"));
pub const ClipboardDocumentCheck: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clipboard-document-check", "outline"));
pub const ClipboardDocumentList: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clipboard-document-list", "outline"));
pub const Clock: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clock", "outline"));
pub const Cloud: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cloud", "outline"));
pub const CloudArrowDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cloud-arrow-down", "outline"));
pub const CloudArrowUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cloud-arrow-up", "outline"));
pub const CodeBracket: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "code-bracket", "outline"));
pub const CodeBracketSquare: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "code-bracket-square", "outline"));
pub const Cog: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cog", "outline"));
pub const Cog6Tooth: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cog-6-tooth", "outline"));
pub const Cog8Tooth: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cog-8-tooth", "outline"));
pub const CommandLine: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "command-line", "outline"));
pub const ComputerDesktop: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "computer-desktop", "outline"));
pub const CpuChip: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cpu-chip", "outline"));
pub const CreditCard: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "credit-card", "outline"));
pub const Cube: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cube", "outline"));
pub const CubeTransparent: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cube-transparent", "outline"));
pub const CurrencyBangladeshi: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-bangladeshi", "outline"));
pub const CurrencyDollar: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-dollar", "outline"));
pub const CurrencyEuro: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-euro", "outline"));
pub const CurrencyPound: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-pound", "outline"));
pub const CurrencyRupee: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-rupee", "outline"));
pub const CurrencyYen: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-yen", "outline"));
pub const CursorArrowRays: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cursor-arrow-rays", "outline"));
pub const CursorArrowRipple: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cursor-arrow-ripple", "outline"));
pub const DevicePhoneMobile: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "device-phone-mobile", "outline"));
pub const DeviceTablet: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "device-tablet", "outline"));
pub const Divide: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "divide", "outline"));
pub const Document: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document", "outline"));
pub const DocumentArrowDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-arrow-down", "outline"));
pub const DocumentArrowUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-arrow-up", "outline"));
pub const DocumentChartBar: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-chart-bar", "outline"));
pub const DocumentCheck: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-check", "outline"));
pub const DocumentCurrencyBangladeshi: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-bangladeshi", "outline"));
pub const DocumentCurrencyDollar: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-dollar", "outline"));
pub const DocumentCurrencyEuro: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-euro", "outline"));
pub const DocumentCurrencyPound: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-pound", "outline"));
pub const DocumentCurrencyRupee: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-rupee", "outline"));
pub const DocumentCurrencyYen: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-yen", "outline"));
pub const DocumentDuplicate: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-duplicate", "outline"));
pub const DocumentMagnifyingGlass: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-magnifying-glass", "outline"));
pub const DocumentMinus: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-minus", "outline"));
pub const DocumentPlus: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-plus", "outline"));
pub const DocumentText: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-text", "outline"));
pub const EllipsisHorizontal: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "ellipsis-horizontal", "outline"));
pub const EllipsisHorizontalCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "ellipsis-horizontal-circle", "outline"));
pub const EllipsisVertical: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "ellipsis-vertical", "outline"));
pub const Envelope: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "envelope", "outline"));
pub const EnvelopeOpen: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "envelope-open", "outline"));
pub const Equals: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "equals", "outline"));
pub const ExclamationCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "exclamation-circle", "outline"));
pub const ExclamationTriangle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "exclamation-triangle", "outline"));
pub const Eye: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "eye", "outline"));
pub const EyeDropper: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "eye-dropper", "outline"));
pub const EyeSlash: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "eye-slash", "outline"));
pub const FaceFrown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "face-frown", "outline"));
pub const FaceSmile: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "face-smile", "outline"));
pub const Film: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "film", "outline"));
pub const FingerPrint: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "finger-print", "outline"));
pub const Fire: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "fire", "outline"));
pub const Flag: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "flag", "outline"));
pub const Folder: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder", "outline"));
pub const FolderArrowDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder-arrow-down", "outline"));
pub const FolderMinus: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder-minus", "outline"));
pub const FolderOpen: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder-open", "outline"));
pub const FolderPlus: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder-plus", "outline"));
pub const Forward: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "forward", "outline"));
pub const Funnel: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "funnel", "outline"));
pub const Gif: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "gif", "outline"));
pub const Gift: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "gift", "outline"));
pub const GiftTop: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "gift-top", "outline"));
pub const GlobeAlt: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "globe-alt", "outline"));
pub const GlobeAmericas: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "globe-americas", "outline"));
pub const GlobeAsiaAustralia: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "globe-asia-australia", "outline"));
pub const GlobeEuropeAfrica: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "globe-europe-africa", "outline"));
pub const H1: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "h1", "outline"));
pub const H2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "h2", "outline"));
pub const H3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "h3", "outline"));
pub const HandRaised: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "hand-raised", "outline"));
pub const HandThumbDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "hand-thumb-down", "outline"));
pub const HandThumbUp: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "hand-thumb-up", "outline"));
pub const Hashtag: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "hashtag", "outline"));
pub const Heart: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "heart", "outline"));
pub const Home: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "home", "outline"));
pub const HomeModern: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "home-modern", "outline"));
pub const Identification: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "identification", "outline"));
pub const Inbox: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "inbox", "outline"));
pub const InboxArrowDown: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "inbox-arrow-down", "outline"));
pub const InboxStack: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "inbox-stack", "outline"));
pub const InformationCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "information-circle", "outline"));
pub const Italic: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "italic", "outline"));
pub const Key: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "key", "outline"));
pub const Language: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "language", "outline"));
pub const Lifebuoy: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "lifebuoy", "outline"));
pub const LightBulb: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "light-bulb", "outline"));
pub const Link: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "link", "outline"));
pub const LinkSlash: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "link-slash", "outline"));
pub const ListBullet: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "list-bullet", "outline"));
pub const LockClosed: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "lock-closed", "outline"));
pub const LockOpen: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "lock-open", "outline"));
pub const MagnifyingGlass: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "magnifying-glass", "outline"));
pub const MagnifyingGlassCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "magnifying-glass-circle", "outline"));
pub const MagnifyingGlassMinus: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "magnifying-glass-minus", "outline"));
pub const MagnifyingGlassPlus: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "magnifying-glass-plus", "outline"));
pub const Map: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "map", "outline"));
pub const MapPin: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "map-pin", "outline"));
pub const Megaphone: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "megaphone", "outline"));
pub const Microphone: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "microphone", "outline"));
pub const Minus: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "minus", "outline"));
pub const MinusCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "minus-circle", "outline"));
pub const MinusSmall: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "minus-small", "outline"));
pub const Moon: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "moon", "outline"));
pub const MusicalNote: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "musical-note", "outline"));
pub const Newspaper: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "newspaper", "outline"));
pub const NoSymbol: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "no-symbol", "outline"));
pub const NumberedList: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "numbered-list", "outline"));
pub const PaintBrush: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "paint-brush", "outline"));
pub const PaperAirplane: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "paper-airplane", "outline"));
pub const PaperClip: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "paper-clip", "outline"));
pub const Pause: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "pause", "outline"));
pub const PauseCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "pause-circle", "outline"));
pub const Pencil: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "pencil", "outline"));
pub const PencilSquare: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "pencil-square", "outline"));
pub const PercentBadge: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "percent-badge", "outline"));
pub const Phone: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "phone", "outline"));
pub const PhoneArrowDownLeft: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "phone-arrow-down-left", "outline"));
pub const PhoneArrowUpRight: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "phone-arrow-up-right", "outline"));
pub const PhoneXMark: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "phone-x-mark", "outline"));
pub const Photo: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "photo", "outline"));
pub const Play: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "play", "outline"));
pub const PlayCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "play-circle", "outline"));
pub const PlayPause: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "play-pause", "outline"));
pub const Plus: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "plus", "outline"));
pub const PlusCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "plus-circle", "outline"));
pub const PlusSmall: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "plus-small", "outline"));
pub const Power: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "power", "outline"));
pub const PresentationChartBar: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "presentation-chart-bar", "outline"));
pub const PresentationChartLine: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "presentation-chart-line", "outline"));
pub const Printer: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "printer", "outline"));
pub const PuzzlePiece: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "puzzle-piece", "outline"));
pub const QrCode: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "qr-code", "outline"));
pub const QuestionMarkCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "question-mark-circle", "outline"));
pub const QueueList: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "queue-list", "outline"));
pub const Radio: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "radio", "outline"));
pub const ReceiptPercent: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "receipt-percent", "outline"));
pub const ReceiptRefund: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "receipt-refund", "outline"));
pub const RectangleGroup: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "rectangle-group", "outline"));
pub const RectangleStack: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "rectangle-stack", "outline"));
pub const RocketLaunch: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "rocket-launch", "outline"));
pub const Rss: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "rss", "outline"));
pub const Scale: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "scale", "outline"));
pub const Scissors: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "scissors", "outline"));
pub const Server: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "server", "outline"));
pub const ServerStack: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "server-stack", "outline"));
pub const Share: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "share", "outline"));
pub const ShieldCheck: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "shield-check", "outline"));
pub const ShieldExclamation: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "shield-exclamation", "outline"));
pub const ShoppingBag: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "shopping-bag", "outline"));
pub const ShoppingCart: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "shopping-cart", "outline"));
pub const Signal: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "signal", "outline"));
pub const SignalSlash: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "signal-slash", "outline"));
pub const Slash: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "slash", "outline"));
pub const Sparkles: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "sparkles", "outline"));
pub const SpeakerWave: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "speaker-wave", "outline"));
pub const SpeakerXMark: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "speaker-x-mark", "outline"));
pub const Square2Stack: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "square-2-stack", "outline"));
pub const Square3Stack3d: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "square-3-stack-3d", "outline"));
pub const Squares2x2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "squares-2x2", "outline"));
pub const SquaresPlus: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "squares-plus", "outline"));
pub const Star: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "star", "outline"));
pub const Stop: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "stop", "outline"));
pub const StopCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "stop-circle", "outline"));
pub const Strikethrough: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "strikethrough", "outline"));
pub const Sun: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "sun", "outline"));
pub const Swatch: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "swatch", "outline"));
pub const TableCells: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "table-cells", "outline"));
pub const Tag: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "tag", "outline"));
pub const Ticket: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "ticket", "outline"));
pub const Trash: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "trash", "outline"));
pub const Trophy: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "trophy", "outline"));
pub const Truck: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "truck", "outline"));
pub const Tv: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "tv", "outline"));
pub const Underline: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "underline", "outline"));
pub const User: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user", "outline"));
pub const UserCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user-circle", "outline"));
pub const UserGroup: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user-group", "outline"));
pub const UserMinus: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user-minus", "outline"));
pub const UserPlus: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user-plus", "outline"));
pub const Users: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "users", "outline"));
pub const Variable: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "variable", "outline"));
pub const VideoCamera: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "video-camera", "outline"));
pub const VideoCameraSlash: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "video-camera-slash", "outline"));
pub const ViewColumns: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "view-columns", "outline"));
pub const ViewfinderCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "viewfinder-circle", "outline"));
pub const Wallet: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "wallet", "outline"));
pub const Wifi: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "wifi", "outline"));
pub const Window: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "window", "outline"));
pub const Wrench: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "wrench", "outline"));
pub const WrenchScrewdriver: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "wrench-screwdriver", "outline"));
pub const XCircle: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "x-circle", "outline"));
pub const XMark: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "x-mark", "outline"));
pub const AcademicCap2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "academic-cap", "solid"));
pub const AdjustmentsHorizontal2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "adjustments-horizontal", "solid"));
pub const AdjustmentsVertical2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "adjustments-vertical", "solid"));
pub const ArchiveBox2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "archive-box", "solid"));
pub const ArchiveBoxArrowDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "archive-box-arrow-down", "solid"));
pub const ArchiveBoxXMark2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "archive-box-x-mark", "solid"));
pub const ArrowDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down", "solid"));
pub const ArrowDownCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-circle", "solid"));
pub const ArrowDownLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-left", "solid"));
pub const ArrowDownOnSquare2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-on-square", "solid"));
pub const ArrowDownOnSquareStack2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-on-square-stack", "solid"));
pub const ArrowDownRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-right", "solid"));
pub const ArrowDownTray2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-tray", "solid"));
pub const ArrowLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left", "solid"));
pub const ArrowLeftCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left-circle", "solid"));
pub const ArrowLeftEndOnRectangle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left-end-on-rectangle", "solid"));
pub const ArrowLeftOnRectangle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left-on-rectangle", "solid"));
pub const ArrowLeftStartOnRectangle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left-start-on-rectangle", "solid"));
pub const ArrowLongDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-long-down", "solid"));
pub const ArrowLongLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-long-left", "solid"));
pub const ArrowLongRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-long-right", "solid"));
pub const ArrowLongUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-long-up", "solid"));
pub const ArrowPath2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-path", "solid"));
pub const ArrowPathRoundedSquare2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-path-rounded-square", "solid"));
pub const ArrowRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right", "solid"));
pub const ArrowRightCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right-circle", "solid"));
pub const ArrowRightEndOnRectangle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right-end-on-rectangle", "solid"));
pub const ArrowRightOnRectangle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right-on-rectangle", "solid"));
pub const ArrowRightStartOnRectangle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right-start-on-rectangle", "solid"));
pub const ArrowSmallDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-small-down", "solid"));
pub const ArrowSmallLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-small-left", "solid"));
pub const ArrowSmallRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-small-right", "solid"));
pub const ArrowSmallUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-small-up", "solid"));
pub const ArrowTopRightOnSquare2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-top-right-on-square", "solid"));
pub const ArrowTrendingDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-trending-down", "solid"));
pub const ArrowTrendingUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-trending-up", "solid"));
pub const ArrowTurnDownLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-down-left", "solid"));
pub const ArrowTurnDownRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-down-right", "solid"));
pub const ArrowTurnLeftDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-left-down", "solid"));
pub const ArrowTurnLeftUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-left-up", "solid"));
pub const ArrowTurnRightDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-right-down", "solid"));
pub const ArrowTurnRightUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-right-up", "solid"));
pub const ArrowTurnUpLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-up-left", "solid"));
pub const ArrowTurnUpRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-up-right", "solid"));
pub const ArrowUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up", "solid"));
pub const ArrowUpCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-circle", "solid"));
pub const ArrowUpLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-left", "solid"));
pub const ArrowUpOnSquare2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-on-square", "solid"));
pub const ArrowUpOnSquareStack2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-on-square-stack", "solid"));
pub const ArrowUpRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-right", "solid"));
pub const ArrowUpTray2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-tray", "solid"));
pub const ArrowUturnDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-uturn-down", "solid"));
pub const ArrowUturnLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-uturn-left", "solid"));
pub const ArrowUturnRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-uturn-right", "solid"));
pub const ArrowUturnUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-uturn-up", "solid"));
pub const ArrowsPointingIn2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrows-pointing-in", "solid"));
pub const ArrowsPointingOut2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrows-pointing-out", "solid"));
pub const ArrowsRightLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrows-right-left", "solid"));
pub const ArrowsUpDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrows-up-down", "solid"));
pub const AtSymbol2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "at-symbol", "solid"));
pub const Backspace2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "backspace", "solid"));
pub const Backward2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "backward", "solid"));
pub const Banknotes2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "banknotes", "solid"));
pub const Bars22: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-2", "solid"));
pub const Bars32: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-3", "solid"));
pub const Bars3BottomLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-3-bottom-left", "solid"));
pub const Bars3BottomRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-3-bottom-right", "solid"));
pub const Bars3CenterLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-3-center-left", "solid"));
pub const Bars42: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-4", "solid"));
pub const BarsArrowDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-arrow-down", "solid"));
pub const BarsArrowUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-arrow-up", "solid"));
pub const Battery02: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "battery-0", "solid"));
pub const Battery1002: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "battery-100", "solid"));
pub const Battery502: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "battery-50", "solid"));
pub const Beaker2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "beaker", "solid"));
pub const Bell2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bell", "solid"));
pub const BellAlert2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bell-alert", "solid"));
pub const BellSlash2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bell-slash", "solid"));
pub const BellSnooze2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bell-snooze", "solid"));
pub const Bold2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bold", "solid"));
pub const Bolt2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bolt", "solid"));
pub const BoltSlash2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bolt-slash", "solid"));
pub const BookOpen2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "book-open", "solid"));
pub const Bookmark2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bookmark", "solid"));
pub const BookmarkSlash2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bookmark-slash", "solid"));
pub const BookmarkSquare2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bookmark-square", "solid"));
pub const Briefcase2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "briefcase", "solid"));
pub const BugAnt2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bug-ant", "solid"));
pub const BuildingLibrary2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "building-library", "solid"));
pub const BuildingOffice3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "building-office", "solid"));
pub const BuildingOffice22: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "building-office-2", "solid"));
pub const BuildingStorefront2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "building-storefront", "solid"));
pub const Cake2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cake", "solid"));
pub const Calculator2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "calculator", "solid"));
pub const Calendar2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "calendar", "solid"));
pub const CalendarDateRange2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "calendar-date-range", "solid"));
pub const CalendarDays2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "calendar-days", "solid"));
pub const Camera2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "camera", "solid"));
pub const ChartBar2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chart-bar", "solid"));
pub const ChartBarSquare2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chart-bar-square", "solid"));
pub const ChartPie2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chart-pie", "solid"));
pub const ChatBubbleBottomCenter2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-bottom-center", "solid"));
pub const ChatBubbleBottomCenterText2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-bottom-center-text", "solid"));
pub const ChatBubbleLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-left", "solid"));
pub const ChatBubbleLeftEllipsis2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-left-ellipsis", "solid"));
pub const ChatBubbleLeftRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-left-right", "solid"));
pub const ChatBubbleOvalLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-oval-left", "solid"));
pub const ChatBubbleOvalLeftEllipsis2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-oval-left-ellipsis", "solid"));
pub const Check2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "check", "solid"));
pub const CheckBadge2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "check-badge", "solid"));
pub const CheckCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "check-circle", "solid"));
pub const ChevronDoubleDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-double-down", "solid"));
pub const ChevronDoubleLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-double-left", "solid"));
pub const ChevronDoubleRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-double-right", "solid"));
pub const ChevronDoubleUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-double-up", "solid"));
pub const ChevronDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-down", "solid"));
pub const ChevronLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-left", "solid"));
pub const ChevronRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-right", "solid"));
pub const ChevronUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-up", "solid"));
pub const ChevronUpDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-up-down", "solid"));
pub const CircleStack2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "circle-stack", "solid"));
pub const Clipboard2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clipboard", "solid"));
pub const ClipboardDocument2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clipboard-document", "solid"));
pub const ClipboardDocumentCheck2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clipboard-document-check", "solid"));
pub const ClipboardDocumentList2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clipboard-document-list", "solid"));
pub const Clock2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clock", "solid"));
pub const Cloud2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cloud", "solid"));
pub const CloudArrowDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cloud-arrow-down", "solid"));
pub const CloudArrowUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cloud-arrow-up", "solid"));
pub const CodeBracket2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "code-bracket", "solid"));
pub const CodeBracketSquare2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "code-bracket-square", "solid"));
pub const Cog2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cog", "solid"));
pub const Cog6Tooth2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cog-6-tooth", "solid"));
pub const Cog8Tooth2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cog-8-tooth", "solid"));
pub const CommandLine2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "command-line", "solid"));
pub const ComputerDesktop2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "computer-desktop", "solid"));
pub const CpuChip2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cpu-chip", "solid"));
pub const CreditCard2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "credit-card", "solid"));
pub const Cube2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cube", "solid"));
pub const CubeTransparent2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cube-transparent", "solid"));
pub const CurrencyBangladeshi2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-bangladeshi", "solid"));
pub const CurrencyDollar2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-dollar", "solid"));
pub const CurrencyEuro2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-euro", "solid"));
pub const CurrencyPound2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-pound", "solid"));
pub const CurrencyRupee2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-rupee", "solid"));
pub const CurrencyYen2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-yen", "solid"));
pub const CursorArrowRays2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cursor-arrow-rays", "solid"));
pub const CursorArrowRipple2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cursor-arrow-ripple", "solid"));
pub const DevicePhoneMobile2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "device-phone-mobile", "solid"));
pub const DeviceTablet2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "device-tablet", "solid"));
pub const Divide2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "divide", "solid"));
pub const Document2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document", "solid"));
pub const DocumentArrowDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-arrow-down", "solid"));
pub const DocumentArrowUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-arrow-up", "solid"));
pub const DocumentChartBar2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-chart-bar", "solid"));
pub const DocumentCheck2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-check", "solid"));
pub const DocumentCurrencyBangladeshi2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-bangladeshi", "solid"));
pub const DocumentCurrencyDollar2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-dollar", "solid"));
pub const DocumentCurrencyEuro2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-euro", "solid"));
pub const DocumentCurrencyPound2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-pound", "solid"));
pub const DocumentCurrencyRupee2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-rupee", "solid"));
pub const DocumentCurrencyYen2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-yen", "solid"));
pub const DocumentDuplicate2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-duplicate", "solid"));
pub const DocumentMagnifyingGlass2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-magnifying-glass", "solid"));
pub const DocumentMinus2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-minus", "solid"));
pub const DocumentPlus2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-plus", "solid"));
pub const DocumentText2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-text", "solid"));
pub const EllipsisHorizontal2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "ellipsis-horizontal", "solid"));
pub const EllipsisHorizontalCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "ellipsis-horizontal-circle", "solid"));
pub const EllipsisVertical2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "ellipsis-vertical", "solid"));
pub const Envelope2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "envelope", "solid"));
pub const EnvelopeOpen2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "envelope-open", "solid"));
pub const Equals2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "equals", "solid"));
pub const ExclamationCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "exclamation-circle", "solid"));
pub const ExclamationTriangle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "exclamation-triangle", "solid"));
pub const Eye2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "eye", "solid"));
pub const EyeDropper2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "eye-dropper", "solid"));
pub const EyeSlash2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "eye-slash", "solid"));
pub const FaceFrown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "face-frown", "solid"));
pub const FaceSmile2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "face-smile", "solid"));
pub const Film2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "film", "solid"));
pub const FingerPrint2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "finger-print", "solid"));
pub const Fire2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "fire", "solid"));
pub const Flag2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "flag", "solid"));
pub const Folder2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder", "solid"));
pub const FolderArrowDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder-arrow-down", "solid"));
pub const FolderMinus2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder-minus", "solid"));
pub const FolderOpen2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder-open", "solid"));
pub const FolderPlus2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder-plus", "solid"));
pub const Forward2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "forward", "solid"));
pub const Funnel2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "funnel", "solid"));
pub const Gif2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "gif", "solid"));
pub const Gift2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "gift", "solid"));
pub const GiftTop2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "gift-top", "solid"));
pub const GlobeAlt2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "globe-alt", "solid"));
pub const GlobeAmericas2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "globe-americas", "solid"));
pub const GlobeAsiaAustralia2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "globe-asia-australia", "solid"));
pub const GlobeEuropeAfrica2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "globe-europe-africa", "solid"));
pub const H12: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "h1", "solid"));
pub const H22: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "h2", "solid"));
pub const H32: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "h3", "solid"));
pub const HandRaised2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "hand-raised", "solid"));
pub const HandThumbDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "hand-thumb-down", "solid"));
pub const HandThumbUp2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "hand-thumb-up", "solid"));
pub const Hashtag2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "hashtag", "solid"));
pub const Heart2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "heart", "solid"));
pub const Home2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "home", "solid"));
pub const HomeModern2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "home-modern", "solid"));
pub const Identification2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "identification", "solid"));
pub const Inbox2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "inbox", "solid"));
pub const InboxArrowDown2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "inbox-arrow-down", "solid"));
pub const InboxStack2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "inbox-stack", "solid"));
pub const InformationCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "information-circle", "solid"));
pub const Italic2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "italic", "solid"));
pub const Key2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "key", "solid"));
pub const Language2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "language", "solid"));
pub const Lifebuoy2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "lifebuoy", "solid"));
pub const LightBulb2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "light-bulb", "solid"));
pub const Link2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "link", "solid"));
pub const LinkSlash2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "link-slash", "solid"));
pub const ListBullet2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "list-bullet", "solid"));
pub const LockClosed2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "lock-closed", "solid"));
pub const LockOpen2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "lock-open", "solid"));
pub const MagnifyingGlass2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "magnifying-glass", "solid"));
pub const MagnifyingGlassCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "magnifying-glass-circle", "solid"));
pub const MagnifyingGlassMinus2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "magnifying-glass-minus", "solid"));
pub const MagnifyingGlassPlus2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "magnifying-glass-plus", "solid"));
pub const Map2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "map", "solid"));
pub const MapPin2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "map-pin", "solid"));
pub const Megaphone2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "megaphone", "solid"));
pub const Microphone2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "microphone", "solid"));
pub const Minus2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "minus", "solid"));
pub const MinusCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "minus-circle", "solid"));
pub const MinusSmall2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "minus-small", "solid"));
pub const Moon2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "moon", "solid"));
pub const MusicalNote2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "musical-note", "solid"));
pub const Newspaper2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "newspaper", "solid"));
pub const NoSymbol2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "no-symbol", "solid"));
pub const NumberedList2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "numbered-list", "solid"));
pub const PaintBrush2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "paint-brush", "solid"));
pub const PaperAirplane2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "paper-airplane", "solid"));
pub const PaperClip2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "paper-clip", "solid"));
pub const Pause2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "pause", "solid"));
pub const PauseCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "pause-circle", "solid"));
pub const Pencil2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "pencil", "solid"));
pub const PencilSquare2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "pencil-square", "solid"));
pub const PercentBadge2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "percent-badge", "solid"));
pub const Phone2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "phone", "solid"));
pub const PhoneArrowDownLeft2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "phone-arrow-down-left", "solid"));
pub const PhoneArrowUpRight2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "phone-arrow-up-right", "solid"));
pub const PhoneXMark2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "phone-x-mark", "solid"));
pub const Photo2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "photo", "solid"));
pub const Play2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "play", "solid"));
pub const PlayCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "play-circle", "solid"));
pub const PlayPause2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "play-pause", "solid"));
pub const Plus2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "plus", "solid"));
pub const PlusCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "plus-circle", "solid"));
pub const PlusSmall2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "plus-small", "solid"));
pub const Power2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "power", "solid"));
pub const PresentationChartBar2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "presentation-chart-bar", "solid"));
pub const PresentationChartLine2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "presentation-chart-line", "solid"));
pub const Printer2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "printer", "solid"));
pub const PuzzlePiece2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "puzzle-piece", "solid"));
pub const QrCode2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "qr-code", "solid"));
pub const QuestionMarkCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "question-mark-circle", "solid"));
pub const QueueList2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "queue-list", "solid"));
pub const Radio2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "radio", "solid"));
pub const ReceiptPercent2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "receipt-percent", "solid"));
pub const ReceiptRefund2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "receipt-refund", "solid"));
pub const RectangleGroup2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "rectangle-group", "solid"));
pub const RectangleStack2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "rectangle-stack", "solid"));
pub const RocketLaunch2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "rocket-launch", "solid"));
pub const Rss2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "rss", "solid"));
pub const Scale2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "scale", "solid"));
pub const Scissors2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "scissors", "solid"));
pub const Server2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "server", "solid"));
pub const ServerStack2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "server-stack", "solid"));
pub const Share2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "share", "solid"));
pub const ShieldCheck2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "shield-check", "solid"));
pub const ShieldExclamation2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "shield-exclamation", "solid"));
pub const ShoppingBag2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "shopping-bag", "solid"));
pub const ShoppingCart2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "shopping-cart", "solid"));
pub const Signal2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "signal", "solid"));
pub const SignalSlash2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "signal-slash", "solid"));
pub const Slash2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "slash", "solid"));
pub const Sparkles2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "sparkles", "solid"));
pub const SpeakerWave2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "speaker-wave", "solid"));
pub const SpeakerXMark2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "speaker-x-mark", "solid"));
pub const Square2Stack2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "square-2-stack", "solid"));
pub const Square3Stack3d2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "square-3-stack-3d", "solid"));
pub const Squares2x22: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "squares-2x2", "solid"));
pub const SquaresPlus2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "squares-plus", "solid"));
pub const Star2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "star", "solid"));
pub const Stop2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "stop", "solid"));
pub const StopCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "stop-circle", "solid"));
pub const Strikethrough2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "strikethrough", "solid"));
pub const Sun2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "sun", "solid"));
pub const Swatch2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "swatch", "solid"));
pub const TableCells2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "table-cells", "solid"));
pub const Tag2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "tag", "solid"));
pub const Ticket2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "ticket", "solid"));
pub const Trash2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "trash", "solid"));
pub const Trophy2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "trophy", "solid"));
pub const Truck2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "truck", "solid"));
pub const Tv2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "tv", "solid"));
pub const Underline2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "underline", "solid"));
pub const User2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user", "solid"));
pub const UserCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user-circle", "solid"));
pub const UserGroup2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user-group", "solid"));
pub const UserMinus2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user-minus", "solid"));
pub const UserPlus2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user-plus", "solid"));
pub const Users2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "users", "solid"));
pub const Variable2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "variable", "solid"));
pub const VideoCamera2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "video-camera", "solid"));
pub const VideoCameraSlash2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "video-camera-slash", "solid"));
pub const ViewColumns2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "view-columns", "solid"));
pub const ViewfinderCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "viewfinder-circle", "solid"));
pub const Wallet2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "wallet", "solid"));
pub const Wifi2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "wifi", "solid"));
pub const Window2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "window", "solid"));
pub const Wrench2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "wrench", "solid"));
pub const WrenchScrewdriver2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "wrench-screwdriver", "solid"));
pub const XCircle2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "x-circle", "solid"));
pub const XMark2: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "x-mark", "solid"));
pub const AcademicCap3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "academic-cap", "solid-20"));
pub const AdjustmentsHorizontal3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "adjustments-horizontal", "solid-20"));
pub const AdjustmentsVertical3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "adjustments-vertical", "solid-20"));
pub const ArchiveBox3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "archive-box", "solid-20"));
pub const ArchiveBoxArrowDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "archive-box-arrow-down", "solid-20"));
pub const ArchiveBoxXMark3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "archive-box-x-mark", "solid-20"));
pub const ArrowDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down", "solid-20"));
pub const ArrowDownCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-circle", "solid-20"));
pub const ArrowDownLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-left", "solid-20"));
pub const ArrowDownOnSquare3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-on-square", "solid-20"));
pub const ArrowDownOnSquareStack3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-on-square-stack", "solid-20"));
pub const ArrowDownRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-right", "solid-20"));
pub const ArrowDownTray3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-down-tray", "solid-20"));
pub const ArrowLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left", "solid-20"));
pub const ArrowLeftCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left-circle", "solid-20"));
pub const ArrowLeftEndOnRectangle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left-end-on-rectangle", "solid-20"));
pub const ArrowLeftOnRectangle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left-on-rectangle", "solid-20"));
pub const ArrowLeftStartOnRectangle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-left-start-on-rectangle", "solid-20"));
pub const ArrowLongDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-long-down", "solid-20"));
pub const ArrowLongLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-long-left", "solid-20"));
pub const ArrowLongRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-long-right", "solid-20"));
pub const ArrowLongUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-long-up", "solid-20"));
pub const ArrowPath3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-path", "solid-20"));
pub const ArrowPathRoundedSquare3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-path-rounded-square", "solid-20"));
pub const ArrowRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right", "solid-20"));
pub const ArrowRightCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right-circle", "solid-20"));
pub const ArrowRightEndOnRectangle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right-end-on-rectangle", "solid-20"));
pub const ArrowRightOnRectangle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right-on-rectangle", "solid-20"));
pub const ArrowRightStartOnRectangle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-right-start-on-rectangle", "solid-20"));
pub const ArrowSmallDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-small-down", "solid-20"));
pub const ArrowSmallLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-small-left", "solid-20"));
pub const ArrowSmallRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-small-right", "solid-20"));
pub const ArrowSmallUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-small-up", "solid-20"));
pub const ArrowTopRightOnSquare3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-top-right-on-square", "solid-20"));
pub const ArrowTrendingDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-trending-down", "solid-20"));
pub const ArrowTrendingUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-trending-up", "solid-20"));
pub const ArrowTurnDownLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-down-left", "solid-20"));
pub const ArrowTurnDownRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-down-right", "solid-20"));
pub const ArrowTurnLeftDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-left-down", "solid-20"));
pub const ArrowTurnLeftUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-left-up", "solid-20"));
pub const ArrowTurnRightDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-right-down", "solid-20"));
pub const ArrowTurnRightUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-right-up", "solid-20"));
pub const ArrowTurnUpLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-up-left", "solid-20"));
pub const ArrowTurnUpRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-turn-up-right", "solid-20"));
pub const ArrowUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up", "solid-20"));
pub const ArrowUpCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-circle", "solid-20"));
pub const ArrowUpLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-left", "solid-20"));
pub const ArrowUpOnSquare3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-on-square", "solid-20"));
pub const ArrowUpOnSquareStack3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-on-square-stack", "solid-20"));
pub const ArrowUpRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-right", "solid-20"));
pub const ArrowUpTray3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-up-tray", "solid-20"));
pub const ArrowUturnDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-uturn-down", "solid-20"));
pub const ArrowUturnLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-uturn-left", "solid-20"));
pub const ArrowUturnRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-uturn-right", "solid-20"));
pub const ArrowUturnUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrow-uturn-up", "solid-20"));
pub const ArrowsPointingIn3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrows-pointing-in", "solid-20"));
pub const ArrowsPointingOut3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrows-pointing-out", "solid-20"));
pub const ArrowsRightLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrows-right-left", "solid-20"));
pub const ArrowsUpDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "arrows-up-down", "solid-20"));
pub const AtSymbol3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "at-symbol", "solid-20"));
pub const Backspace3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "backspace", "solid-20"));
pub const Backward3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "backward", "solid-20"));
pub const Banknotes3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "banknotes", "solid-20"));
pub const Bars23: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-2", "solid-20"));
pub const Bars33: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-3", "solid-20"));
pub const Bars3BottomLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-3-bottom-left", "solid-20"));
pub const Bars3BottomRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-3-bottom-right", "solid-20"));
pub const Bars3CenterLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-3-center-left", "solid-20"));
pub const Bars43: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-4", "solid-20"));
pub const BarsArrowDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-arrow-down", "solid-20"));
pub const BarsArrowUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bars-arrow-up", "solid-20"));
pub const Battery03: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "battery-0", "solid-20"));
pub const Battery1003: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "battery-100", "solid-20"));
pub const Battery503: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "battery-50", "solid-20"));
pub const Beaker3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "beaker", "solid-20"));
pub const Bell3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bell", "solid-20"));
pub const BellAlert3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bell-alert", "solid-20"));
pub const BellSlash3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bell-slash", "solid-20"));
pub const BellSnooze3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bell-snooze", "solid-20"));
pub const Bold3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bold", "solid-20"));
pub const Bolt3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bolt", "solid-20"));
pub const BoltSlash3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bolt-slash", "solid-20"));
pub const BookOpen3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "book-open", "solid-20"));
pub const Bookmark3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bookmark", "solid-20"));
pub const BookmarkSlash3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bookmark-slash", "solid-20"));
pub const BookmarkSquare3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bookmark-square", "solid-20"));
pub const Briefcase3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "briefcase", "solid-20"));
pub const BugAnt3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "bug-ant", "solid-20"));
pub const BuildingLibrary3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "building-library", "solid-20"));
pub const BuildingOffice4: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "building-office", "solid-20"));
pub const BuildingOffice23: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "building-office-2", "solid-20"));
pub const BuildingStorefront3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "building-storefront", "solid-20"));
pub const Cake3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cake", "solid-20"));
pub const Calculator3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "calculator", "solid-20"));
pub const Calendar3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "calendar", "solid-20"));
pub const CalendarDateRange3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "calendar-date-range", "solid-20"));
pub const CalendarDays3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "calendar-days", "solid-20"));
pub const Camera3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "camera", "solid-20"));
pub const ChartBar3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chart-bar", "solid-20"));
pub const ChartBarSquare3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chart-bar-square", "solid-20"));
pub const ChartPie3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chart-pie", "solid-20"));
pub const ChatBubbleBottomCenter3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-bottom-center", "solid-20"));
pub const ChatBubbleBottomCenterText3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-bottom-center-text", "solid-20"));
pub const ChatBubbleLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-left", "solid-20"));
pub const ChatBubbleLeftEllipsis3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-left-ellipsis", "solid-20"));
pub const ChatBubbleLeftRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-left-right", "solid-20"));
pub const ChatBubbleOvalLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-oval-left", "solid-20"));
pub const ChatBubbleOvalLeftEllipsis3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chat-bubble-oval-left-ellipsis", "solid-20"));
pub const Check3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "check", "solid-20"));
pub const CheckBadge3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "check-badge", "solid-20"));
pub const CheckCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "check-circle", "solid-20"));
pub const ChevronDoubleDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-double-down", "solid-20"));
pub const ChevronDoubleLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-double-left", "solid-20"));
pub const ChevronDoubleRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-double-right", "solid-20"));
pub const ChevronDoubleUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-double-up", "solid-20"));
pub const ChevronDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-down", "solid-20"));
pub const ChevronLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-left", "solid-20"));
pub const ChevronRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-right", "solid-20"));
pub const ChevronUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-up", "solid-20"));
pub const ChevronUpDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "chevron-up-down", "solid-20"));
pub const CircleStack3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "circle-stack", "solid-20"));
pub const Clipboard3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clipboard", "solid-20"));
pub const ClipboardDocument3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clipboard-document", "solid-20"));
pub const ClipboardDocumentCheck3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clipboard-document-check", "solid-20"));
pub const ClipboardDocumentList3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clipboard-document-list", "solid-20"));
pub const Clock3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "clock", "solid-20"));
pub const Cloud3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cloud", "solid-20"));
pub const CloudArrowDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cloud-arrow-down", "solid-20"));
pub const CloudArrowUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cloud-arrow-up", "solid-20"));
pub const CodeBracket3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "code-bracket", "solid-20"));
pub const CodeBracketSquare3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "code-bracket-square", "solid-20"));
pub const Cog3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cog", "solid-20"));
pub const Cog6Tooth3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cog-6-tooth", "solid-20"));
pub const Cog8Tooth3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cog-8-tooth", "solid-20"));
pub const CommandLine3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "command-line", "solid-20"));
pub const ComputerDesktop3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "computer-desktop", "solid-20"));
pub const CpuChip3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cpu-chip", "solid-20"));
pub const CreditCard3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "credit-card", "solid-20"));
pub const Cube3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cube", "solid-20"));
pub const CubeTransparent3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cube-transparent", "solid-20"));
pub const CurrencyBangladeshi3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-bangladeshi", "solid-20"));
pub const CurrencyDollar3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-dollar", "solid-20"));
pub const CurrencyEuro3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-euro", "solid-20"));
pub const CurrencyPound3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-pound", "solid-20"));
pub const CurrencyRupee3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-rupee", "solid-20"));
pub const CurrencyYen3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "currency-yen", "solid-20"));
pub const CursorArrowRays3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cursor-arrow-rays", "solid-20"));
pub const CursorArrowRipple3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "cursor-arrow-ripple", "solid-20"));
pub const DevicePhoneMobile3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "device-phone-mobile", "solid-20"));
pub const DeviceTablet3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "device-tablet", "solid-20"));
pub const Divide3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "divide", "solid-20"));
pub const Document3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document", "solid-20"));
pub const DocumentArrowDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-arrow-down", "solid-20"));
pub const DocumentArrowUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-arrow-up", "solid-20"));
pub const DocumentChartBar3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-chart-bar", "solid-20"));
pub const DocumentCheck3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-check", "solid-20"));
pub const DocumentCurrencyBangladeshi3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-bangladeshi", "solid-20"));
pub const DocumentCurrencyDollar3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-dollar", "solid-20"));
pub const DocumentCurrencyEuro3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-euro", "solid-20"));
pub const DocumentCurrencyPound3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-pound", "solid-20"));
pub const DocumentCurrencyRupee3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-rupee", "solid-20"));
pub const DocumentCurrencyYen3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-currency-yen", "solid-20"));
pub const DocumentDuplicate3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-duplicate", "solid-20"));
pub const DocumentMagnifyingGlass3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-magnifying-glass", "solid-20"));
pub const DocumentMinus3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-minus", "solid-20"));
pub const DocumentPlus3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-plus", "solid-20"));
pub const DocumentText3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "document-text", "solid-20"));
pub const EllipsisHorizontal3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "ellipsis-horizontal", "solid-20"));
pub const EllipsisHorizontalCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "ellipsis-horizontal-circle", "solid-20"));
pub const EllipsisVertical3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "ellipsis-vertical", "solid-20"));
pub const Envelope3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "envelope", "solid-20"));
pub const EnvelopeOpen3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "envelope-open", "solid-20"));
pub const Equals3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "equals", "solid-20"));
pub const ExclamationCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "exclamation-circle", "solid-20"));
pub const ExclamationTriangle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "exclamation-triangle", "solid-20"));
pub const Eye3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "eye", "solid-20"));
pub const EyeDropper3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "eye-dropper", "solid-20"));
pub const EyeSlash3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "eye-slash", "solid-20"));
pub const FaceFrown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "face-frown", "solid-20"));
pub const FaceSmile3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "face-smile", "solid-20"));
pub const Film3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "film", "solid-20"));
pub const FingerPrint3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "finger-print", "solid-20"));
pub const Fire3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "fire", "solid-20"));
pub const Flag3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "flag", "solid-20"));
pub const Folder3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder", "solid-20"));
pub const FolderArrowDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder-arrow-down", "solid-20"));
pub const FolderMinus3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder-minus", "solid-20"));
pub const FolderOpen3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder-open", "solid-20"));
pub const FolderPlus3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "folder-plus", "solid-20"));
pub const Forward3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "forward", "solid-20"));
pub const Funnel3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "funnel", "solid-20"));
pub const Gif3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "gif", "solid-20"));
pub const Gift3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "gift", "solid-20"));
pub const GiftTop3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "gift-top", "solid-20"));
pub const GlobeAlt3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "globe-alt", "solid-20"));
pub const GlobeAmericas3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "globe-americas", "solid-20"));
pub const GlobeAsiaAustralia3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "globe-asia-australia", "solid-20"));
pub const GlobeEuropeAfrica3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "globe-europe-africa", "solid-20"));
pub const H13: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "h1", "solid-20"));
pub const H23: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "h2", "solid-20"));
pub const H33: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "h3", "solid-20"));
pub const HandRaised3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "hand-raised", "solid-20"));
pub const HandThumbDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "hand-thumb-down", "solid-20"));
pub const HandThumbUp3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "hand-thumb-up", "solid-20"));
pub const Hashtag3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "hashtag", "solid-20"));
pub const Heart3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "heart", "solid-20"));
pub const Home3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "home", "solid-20"));
pub const HomeModern3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "home-modern", "solid-20"));
pub const Identification3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "identification", "solid-20"));
pub const Inbox3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "inbox", "solid-20"));
pub const InboxArrowDown3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "inbox-arrow-down", "solid-20"));
pub const InboxStack3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "inbox-stack", "solid-20"));
pub const InformationCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "information-circle", "solid-20"));
pub const Italic3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "italic", "solid-20"));
pub const Key3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "key", "solid-20"));
pub const Language3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "language", "solid-20"));
pub const Lifebuoy3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "lifebuoy", "solid-20"));
pub const LightBulb3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "light-bulb", "solid-20"));
pub const Link3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "link", "solid-20"));
pub const LinkSlash3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "link-slash", "solid-20"));
pub const ListBullet3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "list-bullet", "solid-20"));
pub const LockClosed3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "lock-closed", "solid-20"));
pub const LockOpen3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "lock-open", "solid-20"));
pub const MagnifyingGlass3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "magnifying-glass", "solid-20"));
pub const MagnifyingGlassCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "magnifying-glass-circle", "solid-20"));
pub const MagnifyingGlassMinus3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "magnifying-glass-minus", "solid-20"));
pub const MagnifyingGlassPlus3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "magnifying-glass-plus", "solid-20"));
pub const Map3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "map", "solid-20"));
pub const MapPin3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "map-pin", "solid-20"));
pub const Megaphone3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "megaphone", "solid-20"));
pub const Microphone3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "microphone", "solid-20"));
pub const Minus3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "minus", "solid-20"));
pub const MinusCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "minus-circle", "solid-20"));
pub const MinusSmall3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "minus-small", "solid-20"));
pub const Moon3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "moon", "solid-20"));
pub const MusicalNote3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "musical-note", "solid-20"));
pub const Newspaper3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "newspaper", "solid-20"));
pub const NoSymbol3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "no-symbol", "solid-20"));
pub const NumberedList3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "numbered-list", "solid-20"));
pub const PaintBrush3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "paint-brush", "solid-20"));
pub const PaperAirplane3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "paper-airplane", "solid-20"));
pub const PaperClip3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "paper-clip", "solid-20"));
pub const Pause3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "pause", "solid-20"));
pub const PauseCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "pause-circle", "solid-20"));
pub const Pencil3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "pencil", "solid-20"));
pub const PencilSquare3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "pencil-square", "solid-20"));
pub const PercentBadge3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "percent-badge", "solid-20"));
pub const Phone3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "phone", "solid-20"));
pub const PhoneArrowDownLeft3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "phone-arrow-down-left", "solid-20"));
pub const PhoneArrowUpRight3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "phone-arrow-up-right", "solid-20"));
pub const PhoneXMark3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "phone-x-mark", "solid-20"));
pub const Photo3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "photo", "solid-20"));
pub const Play3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "play", "solid-20"));
pub const PlayCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "play-circle", "solid-20"));
pub const PlayPause3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "play-pause", "solid-20"));
pub const Plus3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "plus", "solid-20"));
pub const PlusCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "plus-circle", "solid-20"));
pub const PlusSmall3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "plus-small", "solid-20"));
pub const Power3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "power", "solid-20"));
pub const PresentationChartBar3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "presentation-chart-bar", "solid-20"));
pub const PresentationChartLine3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "presentation-chart-line", "solid-20"));
pub const Printer3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "printer", "solid-20"));
pub const PuzzlePiece3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "puzzle-piece", "solid-20"));
pub const QrCode3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "qr-code", "solid-20"));
pub const QuestionMarkCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "question-mark-circle", "solid-20"));
pub const QueueList3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "queue-list", "solid-20"));
pub const Radio3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "radio", "solid-20"));
pub const ReceiptPercent3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "receipt-percent", "solid-20"));
pub const ReceiptRefund3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "receipt-refund", "solid-20"));
pub const RectangleGroup3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "rectangle-group", "solid-20"));
pub const RectangleStack3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "rectangle-stack", "solid-20"));
pub const RocketLaunch3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "rocket-launch", "solid-20"));
pub const Rss3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "rss", "solid-20"));
pub const Scale3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "scale", "solid-20"));
pub const Scissors3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "scissors", "solid-20"));
pub const Server3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "server", "solid-20"));
pub const ServerStack3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "server-stack", "solid-20"));
pub const Share3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "share", "solid-20"));
pub const ShieldCheck3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "shield-check", "solid-20"));
pub const ShieldExclamation3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "shield-exclamation", "solid-20"));
pub const ShoppingBag3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "shopping-bag", "solid-20"));
pub const ShoppingCart3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "shopping-cart", "solid-20"));
pub const Signal3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "signal", "solid-20"));
pub const SignalSlash3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "signal-slash", "solid-20"));
pub const Slash3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "slash", "solid-20"));
pub const Sparkles3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "sparkles", "solid-20"));
pub const SpeakerWave3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "speaker-wave", "solid-20"));
pub const SpeakerXMark3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "speaker-x-mark", "solid-20"));
pub const Square2Stack3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "square-2-stack", "solid-20"));
pub const Square3Stack3d3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "square-3-stack-3d", "solid-20"));
pub const Squares2x23: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "squares-2x2", "solid-20"));
pub const SquaresPlus3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "squares-plus", "solid-20"));
pub const Star3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "star", "solid-20"));
pub const Stop3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "stop", "solid-20"));
pub const StopCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "stop-circle", "solid-20"));
pub const Strikethrough3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "strikethrough", "solid-20"));
pub const Sun3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "sun", "solid-20"));
pub const Swatch3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "swatch", "solid-20"));
pub const TableCells3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "table-cells", "solid-20"));
pub const Tag3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "tag", "solid-20"));
pub const Ticket3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "ticket", "solid-20"));
pub const Trash3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "trash", "solid-20"));
pub const Trophy3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "trophy", "solid-20"));
pub const Truck3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "truck", "solid-20"));
pub const Tv3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "tv", "solid-20"));
pub const Underline3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "underline", "solid-20"));
pub const User3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user", "solid-20"));
pub const UserCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user-circle", "solid-20"));
pub const UserGroup3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user-group", "solid-20"));
pub const UserMinus3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user-minus", "solid-20"));
pub const UserPlus3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "user-plus", "solid-20"));
pub const Users3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "users", "solid-20"));
pub const Variable3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "variable", "solid-20"));
pub const VideoCamera3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "video-camera", "solid-20"));
pub const VideoCameraSlash3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "video-camera-slash", "solid-20"));
pub const ViewColumns3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "view-columns", "solid-20"));
pub const ViewfinderCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "viewfinder-circle", "solid-20"));
pub const Wallet3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "wallet", "solid-20"));
pub const Wifi3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "wifi", "solid-20"));
pub const Window3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "window", "solid-20"));
pub const Wrench3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "wrench", "solid-20"));
pub const WrenchScrewdriver3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "wrench-screwdriver", "solid-20"));
pub const XCircle3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "x-circle", "solid-20"));
pub const XMark3: super::HeroIcon = super::HeroIcon(super::PackIcon::new(super::IconPack::Heroicons, "x-mark", "solid-20"));
