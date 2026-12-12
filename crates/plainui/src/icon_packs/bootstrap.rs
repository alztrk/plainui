// bootstrap icons (pinned upstream: https://github.com/twbs/icons, license: MIT).

pub const BLOB: &[u8] = include_bytes!("../../assets/icons/bootstrap.blob");

/// (key `<style>/<name>`, byte offset, byte length), sorted by key.
pub const INDEX: &[(&str, u32, u32)] = &[
    ("regular/0-circle", 0, 507),
    ("regular/0-circle-fill", 507, 476),
    ("regular/0-square", 983, 579),
    ("regular/0-square-fill", 1562, 514),
    ("regular/1-circle", 2076, 279),
    ("regular/1-circle-fill", 2355, 250),
    ("regular/1-square", 2605, 366),
    ("regular/1-square-fill", 2971, 286),
    ("regular/123", 3257, 854),
    ("regular/2-circle", 4111, 477),
    ("regular/2-circle-fill", 4588, 457),
    ("regular/2-square", 5045, 564),
    ("regular/2-square-fill", 5609, 484),
    ("regular/3-circle", 6093, 642),
    ("regular/3-circle-fill", 6735, 607),
    ("regular/3-square", 7342, 714),
    ("regular/3-square-fill", 8056, 634),
    ("regular/4-circle", 8690, 421),
    ("regular/4-circle-fill", 9111, 359),
    ("regular/4-square", 9470, 493),
    ("regular/4-square-fill", 9963, 428),
    ("regular/5-circle", 10391, 514),
    ("regular/5-circle-fill", 10905, 495),
    ("regular/5-square", 11400, 601),
    ("regular/5-square-fill", 12001, 521),
    ("regular/6-circle", 12522, 640),
    ("regular/6-circle-fill", 13162, 617),
    ("regular/6-square", 13779, 727),
    ("regular/6-square-fill", 14506, 662),
    ("regular/7-circle", 15168, 279),
    ("regular/7-circle-fill", 15447, 251),
    ("regular/7-square", 15698, 366),
    ("regular/7-square-fill", 16064, 286),
    ("regular/8-circle", 16350, 717),
    ("regular/8-circle-fill", 17067, 686),
    ("regular/8-square", 17753, 804),
    ("regular/8-square-fill", 18557, 737),
    ("regular/9-circle", 19294, 597),
    ("regular/9-circle-fill", 19891, 574),
    ("regular/9-square", 20465, 684),
    ("regular/9-square-fill", 21149, 620),
    ("regular/activity", 21769, 366),
    ("regular/airplane", 22135, 840),
    ("regular/airplane-engines", 22975, 1025),
    ("regular/airplane-engines-fill", 24000, 687),
    ("regular/airplane-fill", 24687, 492),
    ("regular/alarm", 25179, 689),
    ("regular/alarm-fill", 25868, 615),
    ("regular/alexa", 26483, 436),
    ("regular/align-bottom", 26919, 264),
    ("regular/align-center", 27183, 311),
    ("regular/align-end", 27494, 315),
    ("regular/align-middle", 27809, 311),
    ("regular/align-start", 28120, 315),
    ("regular/align-top", 28435, 281),
    ("regular/alipay", 28716, 839),
    ("regular/alphabet", 29555, 1038),
    ("regular/alphabet-uppercase", 30593, 845),
    ("regular/alt", 31438, 324),
    ("regular/amazon", 31762, 1279),
    ("regular/amd", 33041, 230),
    ("regular/android", 33271, 432),
    ("regular/android2", 33703, 1401),
    ("regular/anthropic", 35104, 311),
    ("regular/app", 35415, 278),
    ("regular/app-indicator", 35693, 382),
    ("regular/apple", 36075, 1430),
    ("regular/apple-music", 37505, 1697),
    ("regular/archive", 39202, 394),
    ("regular/archive-fill", 39596, 349),
    ("regular/arrow-90deg-down", 39945, 345),
    ("regular/arrow-90deg-left", 40290, 344),
    ("regular/arrow-90deg-right", 40634, 346),
    ("regular/arrow-90deg-up", 40980, 344),
    ("regular/arrow-bar-down", 41324, 373),
    ("regular/arrow-bar-left", 41697, 373),
    ("regular/arrow-bar-right", 42070, 373),
    ("regular/arrow-bar-up", 42443, 374),
    ("regular/arrow-clockwise", 42817, 349),
    ("regular/arrow-counterclockwise", 43166, 356),
    ("regular/arrow-down", 43522, 308),
    ("regular/arrow-down-circle", 43830, 364),
    ("regular/arrow-down-circle-fill", 44194, 316),
    ("regular/arrow-down-left", 44510, 284),
    ("regular/arrow-down-left-circle", 44794, 363),
    ("regular/arrow-down-left-circle-fill", 45157, 313),
    ("regular/arrow-down-left-square", 45470, 435),
    ("regular/arrow-down-left-square-fill", 45905, 360),
    ("regular/arrow-down-right", 46265, 287),
    ("regular/arrow-down-right-circle", 46552, 365),
    ("regular/arrow-down-right-circle-fill", 46917, 313),
    ("regular/arrow-down-right-square", 47230, 437),
    ("regular/arrow-down-right-square-fill", 47667, 361),
    ("regular/arrow-down-short", 48028, 313),
    ("regular/arrow-down-square", 48341, 436),
    ("regular/arrow-down-square-fill", 48777, 356),
    ("regular/arrow-down-up", 49133, 455),
    ("regular/arrow-left", 49588, 310),
    ("regular/arrow-left-circle", 49898, 363),
    ("regular/arrow-left-circle-fill", 50261, 314),
    ("regular/arrow-left-right", 50575, 451),
    ("regular/arrow-left-short", 51026, 313),
    ("regular/arrow-left-square", 51339, 436),
    ("regular/arrow-left-square-fill", 51775, 358),
    ("regular/arrow-repeat", 52133, 567),
    ("regular/arrow-return-left", 52700, 372),
    ("regular/arrow-return-right", 53072, 371),
    ("regular/arrow-right", 53443, 311),
    ("regular/arrow-right-circle", 53754, 366),
    ("regular/arrow-right-circle-fill", 54120, 317),
    ("regular/arrow-right-short", 54437, 315),
    ("regular/arrow-right-square", 54752, 438),
    ("regular/arrow-right-square-fill", 55190, 357),
    ("regular/arrow-through-heart", 55547, 946),
    ("regular/arrow-through-heart-fill", 56493, 742),
    ("regular/arrow-up", 57235, 308),
    ("regular/arrow-up-circle", 57543, 362),
    ("regular/arrow-up-circle-fill", 57905, 314),
    ("regular/arrow-up-left", 58219, 281),
    ("regular/arrow-up-left-circle", 58500, 358),
    ("regular/arrow-up-left-circle-fill", 58858, 310),
    ("regular/arrow-up-left-square", 59168, 430),
    ("regular/arrow-up-left-square-fill", 59598, 356),
    ("regular/arrow-up-right", 59954, 284),
    ("regular/arrow-up-right-circle", 60238, 361),
    ("regular/arrow-up-right-circle-fill", 60599, 310),
    ("regular/arrow-up-right-square", 60909, 432),
    ("regular/arrow-up-right-square-fill", 61341, 359),
    ("regular/arrow-up-short", 61700, 314),
    ("regular/arrow-up-square", 62014, 433),
    ("regular/arrow-up-square-fill", 62447, 355),
    ("regular/arrows", 62802, 349),
    ("regular/arrows-angle-contract", 63151, 461),
    ("regular/arrows-angle-expand", 63612, 460),
    ("regular/arrows-collapse", 64072, 490),
    ("regular/arrows-collapse-vertical", 64562, 480),
    ("regular/arrows-expand", 65042, 492),
    ("regular/arrows-expand-vertical", 65534, 485),
    ("regular/arrows-fullscreen", 66019, 726),
    ("regular/arrows-move", 66745, 695),
    ("regular/arrows-vertical", 67440, 358),
    ("regular/aspect-ratio", 67798, 472),
    ("regular/aspect-ratio-fill", 68270, 385),
    ("regular/asterisk", 68655, 357),
    ("regular/at", 69012, 786),
    ("regular/award", 69798, 620),
    ("regular/award-fill", 70418, 415),
    ("regular/back", 70833, 315),
    ("regular/backpack", 71148, 607),
    ("regular/backpack-fill", 71755, 547),
    ("regular/backpack2", 72302, 882),
    ("regular/backpack2-fill", 73184, 676),
    ("regular/backpack3", 73860, 923),
    ("regular/backpack3-fill", 74783, 811),
    ("regular/backpack4", 75594, 680),
    ("regular/backpack4-fill", 76274, 538),
    ("regular/backspace", 76812, 580),
    ("regular/backspace-fill", 77392, 452),
    ("regular/backspace-reverse", 77844, 577),
    ("regular/backspace-reverse-fill", 78421, 443),
    ("regular/badge-3d", 78864, 843),
    ("regular/badge-3d-fill", 79707, 783),
    ("regular/badge-4k", 80490, 540),
    ("regular/badge-4k-fill", 81030, 504),
    ("regular/badge-8k", 81534, 854),
    ("regular/badge-8k-fill", 82388, 785),
    ("regular/badge-ad", 83173, 695),
    ("regular/badge-ad-fill", 83868, 642),
    ("regular/badge-ar", 84510, 596),
    ("regular/badge-ar-fill", 85106, 532),
    ("regular/badge-cc", 85638, 828),
    ("regular/badge-cc-fill", 86466, 783),
    ("regular/badge-hd", 87249, 522),
    ("regular/badge-hd-fill", 87771, 474),
    ("regular/badge-sd", 88245, 852),
    ("regular/badge-sd-fill", 89097, 784),
    ("regular/badge-tm", 89881, 453),
    ("regular/badge-tm-fill", 90334, 390),
    ("regular/badge-vo", 90724, 640),
    ("regular/badge-vo-fill", 91364, 578),
    ("regular/badge-vr", 91942, 558),
    ("regular/badge-vr-fill", 92500, 501),
    ("regular/badge-wc", 93001, 701),
    ("regular/badge-wc-fill", 93702, 626),
    ("regular/bag", 94328, 305),
    ("regular/bag-check", 94633, 471),
    ("regular/bag-check-fill", 95104, 379),
    ("regular/bag-dash", 95483, 405),
    ("regular/bag-dash-fill", 95888, 314),
    ("regular/bag-fill", 96202, 270),
    ("regular/bag-heart", 96472, 385),
    ("regular/bag-heart-fill", 96857, 348),
    ("regular/bag-plus", 97205, 456),
    ("regular/bag-plus-fill", 97661, 367),
    ("regular/bag-x", 98028, 535),
    ("regular/bag-x-fill", 98563, 439),
    ("regular/balloon", 99002, 797),
    ("regular/balloon-fill", 99799, 736),
    ("regular/balloon-heart", 100535, 972),
    ("regular/balloon-heart-fill", 101507, 749),
    ("regular/ban", 102256, 284),
    ("regular/ban-fill", 102540, 257),
    ("regular/bandaid", 102797, 959),
    ("regular/bandaid-fill", 103756, 812),
    ("regular/bank", 104568, 456),
    ("regular/bank2", 105024, 422),
    ("regular/bar-chart", 105446, 389),
    ("regular/bar-chart-fill", 105835, 358),
    ("regular/bar-chart-line", 106193, 342),
    ("regular/bar-chart-line-fill", 106535, 309),
    ("regular/bar-chart-steps", 106844, 527),
    ("regular/basket", 107371, 738),
    ("regular/basket-fill", 108109, 559),
    ("regular/basket2", 108668, 581),
    ("regular/basket2-fill", 109249, 525),
    ("regular/basket3", 109774, 461),
    ("regular/basket3-fill", 110235, 447),
    ("regular/battery", 110682, 332),
    ("regular/battery-charging", 111014, 738),
    ("regular/battery-full", 111752, 363),
    ("regular/battery-half", 112115, 362),
    ("regular/battery-low", 112477, 361),
    ("regular/beaker", 112838, 559),
    ("regular/beaker-fill", 113397, 482),
    ("regular/behance", 113879, 1505),
    ("regular/bell", 115384, 517),
    ("regular/bell-fill", 115901, 295),
    ("regular/bell-slash", 116196, 629),
    ("regular/bell-slash-fill", 116825, 384),
    ("regular/bezier", 117209, 981),
    ("regular/bezier2", 118190, 767),
    ("regular/bicycle", 118957, 616),
    ("regular/bing", 119573, 1589),
    ("regular/binoculars", 121162, 1055),
    ("regular/binoculars-fill", 122217, 628),
    ("regular/blockquote-left", 122845, 872),
    ("regular/blockquote-right", 123717, 864),
    ("regular/bluesky", 124581, 580),
    ("regular/bluetooth", 125161, 477),
    ("regular/body-text", 125638, 923),
    ("regular/book", 126561, 770),
    ("regular/book-fill", 127331, 500),
    ("regular/book-half", 127831, 642),
    ("regular/bookmark", 128473, 330),
    ("regular/bookmark-check", 128803, 495),
    ("regular/bookmark-check-fill", 129298, 382),
    ("regular/bookmark-dash", 129680, 429),
    ("regular/bookmark-dash-fill", 130109, 316),
    ("regular/bookmark-fill", 130425, 251),
    ("regular/bookmark-heart", 130676, 441),
    ("regular/bookmark-heart-fill", 131117, 326),
    ("regular/bookmark-plus", 131443, 455),
    ("regular/bookmark-plus-fill", 131898, 368),
    ("regular/bookmark-star", 132266, 683),
    ("regular/bookmark-star-fill", 132949, 615),
    ("regular/bookmark-x", 133564, 556),
    ("regular/bookmark-x-fill", 134120, 439),
    ("regular/bookmarks", 134559, 442),
    ("regular/bookmarks-fill", 135001, 359),
    ("regular/bookshelf", 135360, 293),
    ("regular/boombox", 135653, 754),
    ("regular/boombox-fill", 136407, 714),
    ("regular/bootstrap", 137121, 606),
    ("regular/bootstrap-fill", 137727, 545),
    ("regular/bootstrap-reboot", 138272, 579),
    ("regular/border", 138851, 1407),
    ("regular/border-all", 140258, 229),
    ("regular/border-bottom", 140487, 1149),
    ("regular/border-center", 141636, 1125),
    ("regular/border-inner", 142761, 940),
    ("regular/border-left", 143701, 1182),
    ("regular/border-middle", 144883, 1136),
    ("regular/border-outer", 146019, 533),
    ("regular/border-right", 146552, 1152),
    ("regular/border-style", 147704, 704),
    ("regular/border-top", 148408, 1160),
    ("regular/border-width", 149568, 369),
    ("regular/bounding-box", 149937, 278),
    ("regular/bounding-box-circles", 150215, 543),
    ("regular/box", 150758, 446),
    ("regular/box-arrow-down", 151204, 544),
    ("regular/box-arrow-down-left", 151748, 528),
    ("regular/box-arrow-down-right", 152276, 530),
    ("regular/box-arrow-in-down", 152806, 546),
    ("regular/box-arrow-in-down-left", 153352, 531),
    ("regular/box-arrow-in-down-right", 153883, 537),
    ("regular/box-arrow-in-left", 154420, 544),
    ("regular/box-arrow-in-right", 154964, 548),
    ("regular/box-arrow-in-up", 155512, 543),
    ("regular/box-arrow-in-up-left", 156055, 525),
    ("regular/box-arrow-in-up-right", 156580, 532),
    ("regular/box-arrow-left", 157112, 542),
    ("regular/box-arrow-right", 157654, 547),
    ("regular/box-arrow-up", 158201, 538),
    ("regular/box-arrow-up-left", 158739, 525),
    ("regular/box-arrow-up-right", 159264, 528),
    ("regular/box-fill", 159792, 480),
    ("regular/box-seam", 160272, 490),
    ("regular/box-seam-fill", 160762, 514),
    ("regular/box2", 161276, 317),
    ("regular/box2-fill", 161593, 310),
    ("regular/box2-heart", 161903, 407),
    ("regular/box2-heart-fill", 162310, 389),
    ("regular/boxes", 162699, 782),
    ("regular/braces", 163481, 772),
    ("regular/braces-asterisk", 164253, 985),
    ("regular/bricks", 165238, 574),
    ("regular/briefcase", 165812, 539),
    ("regular/briefcase-fill", 166351, 464),
    ("regular/brightness-alt-high", 166815, 581),
    ("regular/brightness-alt-high-fill", 167396, 543),
    ("regular/brightness-alt-low", 167939, 480),
    ("regular/brightness-alt-low-fill", 168419, 442),
    ("regular/brightness-high", 168861, 818),
    ("regular/brightness-high-fill", 169679, 791),
    ("regular/brightness-low", 170470, 566),
    ("regular/brightness-low-fill", 171036, 540),
    ("regular/brilliance", 171576, 252),
    ("regular/broadcast", 171828, 555),
    ("regular/broadcast-pin", 172383, 590),
    ("regular/browser-chrome", 172973, 525),
    ("regular/browser-edge", 173498, 1165),
    ("regular/browser-firefox", 174663, 1322),
    ("regular/browser-safari", 175985, 2137),
    ("regular/brush", 178122, 1145),
    ("regular/brush-fill", 179267, 683),
    ("regular/bucket", 179950, 410),
    ("regular/bucket-fill", 180360, 334),
    ("regular/bug", 180694, 812),
    ("regular/bug-fill", 181506, 703),
    ("regular/building", 182209, 1010),
    ("regular/building-add", 183219, 1045),
    ("regular/building-check", 184264, 1081),
    ("regular/building-dash", 185345, 1002),
    ("regular/building-down", 186347, 1093),
    ("regular/building-exclamation", 187440, 1049),
    ("regular/building-fill", 188489, 994),
    ("regular/building-fill-add", 189483, 1114),
    ("regular/building-fill-check", 190597, 1150),
    ("regular/building-fill-dash", 191747, 1071),
    ("regular/building-fill-down", 192818, 1162),
    ("regular/building-fill-exclamation", 193980, 1133),
    ("regular/building-fill-gear", 195113, 1587),
    ("regular/building-fill-lock", 196700, 1069),
    ("regular/building-fill-slash", 197769, 1145),
    ("regular/building-fill-up", 198914, 1161),
    ("regular/building-fill-x", 200075, 1196),
    ("regular/building-gear", 201271, 1502),
    ("regular/building-lock", 202773, 1040),
    ("regular/building-slash", 203813, 1076),
    ("regular/building-up", 204889, 1092),
    ("regular/building-x", 205981, 1108),
    ("regular/buildings", 207089, 644),
    ("regular/buildings-fill", 207733, 524),
    ("regular/bullseye", 208257, 434),
    ("regular/bus-front", 208691, 1047),
    ("regular/bus-front-fill", 209738, 898),
    ("regular/c-circle", 210636, 511),
    ("regular/c-circle-fill", 211147, 485),
    ("regular/c-square", 211632, 598),
    ("regular/c-square-fill", 212230, 518),
    ("regular/cake", 212748, 1052),
    ("regular/cake-fill", 213800, 968),
    ("regular/cake2", 214768, 2006),
    ("regular/cake2-fill", 216774, 1705),
    ("regular/calculator", 218479, 1006),
    ("regular/calculator-fill", 219485, 954),
    ("regular/calendar", 220439, 322),
    ("regular/calendar-check", 220761, 467),
    ("regular/calendar-check-fill", 221228, 395),
    ("regular/calendar-date", 221623, 799),
    ("regular/calendar-date-fill", 222422, 768),
    ("regular/calendar-day", 223190, 644),
    ("regular/calendar-day-fill", 223834, 586),
    ("regular/calendar-event", 224420, 424),
    ("regular/calendar-event-fill", 224844, 370),
    ("regular/calendar-fill", 225214, 295),
    ("regular/calendar-heart", 225509, 402),
    ("regular/calendar-heart-fill", 225911, 358),
    ("regular/calendar-minus", 226269, 402),
    ("regular/calendar-minus-fill", 226671, 326),
    ("regular/calendar-month", 226997, 1036),
    ("regular/calendar-month-fill", 228033, 979),
    ("regular/calendar-plus", 229012, 448),
    ("regular/calendar-plus-fill", 229460, 381),
    ("regular/calendar-range", 229841, 405),
    ("regular/calendar-range-fill", 230246, 326),
    ("regular/calendar-week", 230572, 659),
    ("regular/calendar-week-fill", 231231, 612),
    ("regular/calendar-x", 231843, 529),
    ("regular/calendar-x-fill", 232372, 461),
    ("regular/calendar2", 232833, 446),
    ("regular/calendar2-check", 233279, 592),
    ("regular/calendar2-check-fill", 233871, 506),
    ("regular/calendar2-date", 234377, 923),
    ("regular/calendar2-date-fill", 235300, 887),
    ("regular/calendar2-day", 236187, 768),
    ("regular/calendar2-day-fill", 236955, 705),
    ("regular/calendar2-event", 237660, 548),
    ("regular/calendar2-event-fill", 238208, 485),
    ("regular/calendar2-fill", 238693, 377),
    ("regular/calendar2-heart", 239070, 508),
    ("regular/calendar2-heart-fill", 239578, 451),
    ("regular/calendar2-minus", 240029, 528),
    ("regular/calendar2-minus-fill", 240557, 442),
    ("regular/calendar2-month", 240999, 1162),
    ("regular/calendar2-month-fill", 242161, 1110),
    ("regular/calendar2-plus", 243271, 558),
    ("regular/calendar2-plus-fill", 243829, 491),
    ("regular/calendar2-range", 244320, 515),
    ("regular/calendar2-range-fill", 244835, 467),
    ("regular/calendar2-week", 245302, 768),
    ("regular/calendar2-week-fill", 246070, 725),
    ("regular/calendar2-x", 246795, 656),
    ("regular/calendar2-x-fill", 247451, 566),
    ("regular/calendar3", 248017, 666),
    ("regular/calendar3-event", 248683, 381),
    ("regular/calendar3-event-fill", 249064, 270),
    ("regular/calendar3-fill", 249334, 231),
    ("regular/calendar3-range", 249565, 396),
    ("regular/calendar3-range-fill", 249961, 279),
    ("regular/calendar3-week", 250240, 478),
    ("regular/calendar3-week-fill", 250718, 364),
    ("regular/calendar4", 251082, 363),
    ("regular/calendar4-event", 251445, 465),
    ("regular/calendar4-range", 251910, 482),
    ("regular/calendar4-week", 252392, 701),
    ("regular/camera", 253093, 633),
    ("regular/camera-fill", 253726, 467),
    ("regular/camera-reels", 254193, 557),
    ("regular/camera-reels-fill", 254750, 399),
    ("regular/camera-video", 255149, 427),
    ("regular/camera-video-fill", 255576, 324),
    ("regular/camera-video-off", 255900, 521),
    ("regular/camera-video-off-fill", 256421, 392),
    ("regular/camera2", 256813, 544),
    ("regular/capslock", 257357, 464),
    ("regular/capslock-fill", 257821, 368),
    ("regular/capsule", 258189, 279),
    ("regular/capsule-pill", 258468, 381),
    ("regular/car-front", 258849, 1220),
    ("regular/car-front-fill", 260069, 875),
    ("regular/card-checklist", 260944, 719),
    ("regular/card-heading", 261663, 545),
    ("regular/card-image", 262208, 448),
    ("regular/card-list", 262656, 625),
    ("regular/card-text", 263281, 522),
    ("regular/caret-down", 263803, 282),
    ("regular/caret-down-fill", 264085, 265),
    ("regular/caret-down-square", 264350, 386),
    ("regular/caret-down-square-fill", 264736, 302),
    ("regular/caret-left", 265038, 270),
    ("regular/caret-left-fill", 265308, 266),
    ("regular/caret-left-square", 265574, 417),
    ("regular/caret-left-square-fill", 265991, 312),
    ("regular/caret-right", 266303, 279),
    ("regular/caret-right-fill", 266582, 268),
    ("regular/caret-right-square", 266850, 416),
    ("regular/caret-right-square-fill", 267266, 308),
    ("regular/caret-up", 267574, 280),
    ("regular/caret-up-fill", 267854, 265),
    ("regular/caret-up-square", 268119, 412),
    ("regular/caret-up-square-fill", 268531, 304),
    ("regular/cart", 268835, 465),
    ("regular/cart-check", 269300, 569),
    ("regular/cart-check-fill", 269869, 529),
    ("regular/cart-dash", 270398, 506),
    ("regular/cart-dash-fill", 270904, 464),
    ("regular/cart-fill", 271368, 440),
    ("regular/cart-plus", 271808, 554),
    ("regular/cart-plus-fill", 272362, 513),
    ("regular/cart-x", 272875, 635),
    ("regular/cart-x-fill", 273510, 602),
    ("regular/cart2", 274112, 453),
    ("regular/cart3", 274565, 512),
    ("regular/cart4", 275077, 538),
    ("regular/cash", 275615, 328),
    ("regular/cash-coin", 275943, 948),
    ("regular/cash-stack", 276891, 369),
    ("regular/cassette", 277260, 534),
    ("regular/cassette-fill", 277794, 477),
    ("regular/cast", 278271, 465),
    ("regular/cc-circle", 278736, 786),
    ("regular/cc-circle-fill", 279522, 743),
    ("regular/cc-square", 280265, 1622),
    ("regular/cc-square-fill", 281887, 793),
    ("regular/chat", 282680, 574),
    ("regular/chat-dots", 283254, 689),
    ("regular/chat-dots-fill", 283943, 436),
    ("regular/chat-fill", 284379, 328),
    ("regular/chat-heart", 284707, 671),
    ("regular/chat-heart-fill", 285378, 405),
    ("regular/chat-left", 285783, 341),
    ("regular/chat-left-dots", 286124, 457),
    ("regular/chat-left-dots-fill", 286581, 364),
    ("regular/chat-left-fill", 286945, 264),
    ("regular/chat-left-heart", 287209, 433),
    ("regular/chat-left-heart-fill", 287642, 341),
    ("regular/chat-left-quote", 287983, 657),
    ("regular/chat-left-quote-fill", 288640, 869),
    ("regular/chat-left-text", 289509, 537),
    ("regular/chat-left-text-fill", 290046, 385),
    ("regular/chat-quote", 290431, 890),
    ("regular/chat-quote-fill", 291321, 941),
    ("regular/chat-right", 292262, 343),
    ("regular/chat-right-dots", 292605, 459),
    ("regular/chat-right-dots-fill", 293064, 366),
    ("regular/chat-right-fill", 293430, 267),
    ("regular/chat-right-heart", 293697, 435),
    ("regular/chat-right-heart-fill", 294132, 342),
    ("regular/chat-right-quote", 294474, 659),
    ("regular/chat-right-quote-fill", 295133, 816),
    ("regular/chat-right-text", 295949, 539),
    ("regular/chat-right-text-fill", 296488, 393),
    ("regular/chat-square", 296881, 414),
    ("regular/chat-square-dots", 297295, 530),
    ("regular/chat-square-dots-fill", 297825, 397),
    ("regular/chat-square-fill", 298222, 295),
    ("regular/chat-square-heart", 298517, 506),
    ("regular/chat-square-heart-fill", 299023, 372),
    ("regular/chat-square-quote", 299395, 730),
    ("regular/chat-square-quote-fill", 300125, 902),
    ("regular/chat-square-text", 301027, 610),
    ("regular/chat-square-text-fill", 301637, 418),
    ("regular/chat-text", 302055, 770),
    ("regular/chat-text-fill", 302825, 457),
    ("regular/check", 303282, 271),
    ("regular/check-all", 303553, 372),
    ("regular/check-circle", 303925, 369),
    ("regular/check-circle-fill", 304294, 339),
    ("regular/check-lg", 304633, 321),
    ("regular/check-square", 304954, 433),
    ("regular/check-square-fill", 305387, 376),
    ("regular/check2", 305763, 271),
    ("regular/check2-all", 306034, 418),
    ("regular/check2-circle", 306452, 369),
    ("regular/check2-square", 306821, 434),
    ("regular/chevron-bar-contract", 307255, 470),
    ("regular/chevron-bar-down", 307725, 355),
    ("regular/chevron-bar-expand", 308080, 467),
    ("regular/chevron-bar-left", 308547, 353),
    ("regular/chevron-bar-right", 308900, 355),
    ("regular/chevron-bar-up", 309255, 356),
    ("regular/chevron-compact-down", 309611, 299),
    ("regular/chevron-compact-left", 309910, 297),
    ("regular/chevron-compact-right", 310207, 301),
    ("regular/chevron-compact-up", 310508, 273),
    ("regular/chevron-contract", 310781, 408),
    ("regular/chevron-double-down", 311189, 447),
    ("regular/chevron-double-left", 311636, 445),
    ("regular/chevron-double-right", 312081, 448),
    ("regular/chevron-double-up", 312529, 405),
    ("regular/chevron-down", 312934, 289),
    ("regular/chevron-expand", 313223, 404),
    ("regular/chevron-left", 313627, 288),
    ("regular/chevron-right", 313915, 290),
    ("regular/chevron-up", 314205, 267),
    ("regular/circle", 314472, 213),
    ("regular/circle-fill", 314685, 168),
    ("regular/circle-half", 314853, 204),
    ("regular/circle-square", 315057, 384),
    ("regular/claude", 315441, 1584),
    ("regular/clipboard", 317025, 488),
    ("regular/clipboard-check", 317513, 653),
    ("regular/clipboard-check-fill", 318166, 579),
    ("regular/clipboard-data", 318745, 614),
    ("regular/clipboard-data-fill", 319359, 594),
    ("regular/clipboard-fill", 319953, 471),
    ("regular/clipboard-heart", 320424, 598),
    ("regular/clipboard-heart-fill", 321022, 583),
    ("regular/clipboard-minus", 321605, 588),
    ("regular/clipboard-minus-fill", 322193, 510),
    ("regular/clipboard-plus", 322703, 634),
    ("regular/clipboard-plus-fill", 323337, 563),
    ("regular/clipboard-pulse", 323900, 732),
    ("regular/clipboard-x", 324632, 715),
    ("regular/clipboard-x-fill", 325347, 635),
    ("regular/clipboard2", 325982, 524),
    ("regular/clipboard2-check", 326506, 645),
    ("regular/clipboard2-check-fill", 327151, 619),
    ("regular/clipboard2-data", 327770, 663),
    ("regular/clipboard2-data-fill", 328433, 634),
    ("regular/clipboard2-fill", 329067, 510),
    ("regular/clipboard2-heart", 329577, 676),
    ("regular/clipboard2-heart-fill", 330253, 696),
    ("regular/clipboard2-minus", 330949, 579),
    ("regular/clipboard2-minus-fill", 331528, 551),
    ("regular/clipboard2-plus", 332079, 631),
    ("regular/clipboard2-plus-fill", 332710, 605),
    ("regular/clipboard2-pulse", 333315, 770),
    ("regular/clipboard2-pulse-fill", 334085, 759),
    ("regular/clipboard2-x", 334844, 702),
    ("regular/clipboard2-x-fill", 335546, 673),
    ("regular/clock", 336219, 305),
    ("regular/clock-fill", 336524, 262),
    ("regular/clock-history", 336786, 941),
    ("regular/cloud", 337727, 597),
    ("regular/cloud-arrow-down", 338324, 767),
    ("regular/cloud-arrow-down-fill", 339091, 498),
    ("regular/cloud-arrow-up", 339589, 765),
    ("regular/cloud-arrow-up-fill", 340354, 493),
    ("regular/cloud-check", 340847, 760),
    ("regular/cloud-check-fill", 341607, 470),
    ("regular/cloud-download", 342077, 770),
    ("regular/cloud-download-fill", 342847, 526),
    ("regular/cloud-drizzle", 343373, 704),
    ("regular/cloud-drizzle-fill", 344077, 582),
    ("regular/cloud-fill", 344659, 365),
    ("regular/cloud-fog", 345024, 483),
    ("regular/cloud-fog-fill", 345507, 361),
    ("regular/cloud-fog2", 345868, 436),
    ("regular/cloud-fog2-fill", 346304, 352),
    ("regular/cloud-hail", 346656, 786),
    ("regular/cloud-hail-fill", 347442, 656),
    ("regular/cloud-haze", 348098, 543),
    ("regular/cloud-haze-fill", 348641, 421),
    ("regular/cloud-haze2", 349062, 497),
    ("regular/cloud-haze2-fill", 349559, 390),
    ("regular/cloud-lightning", 349949, 517),
    ("regular/cloud-lightning-fill", 350466, 394),
    ("regular/cloud-lightning-rain", 350860, 863),
    ("regular/cloud-lightning-rain-fill", 351723, 740),
    ("regular/cloud-minus", 352463, 657),
    ("regular/cloud-minus-fill", 353120, 406),
    ("regular/cloud-moon", 353526, 648),
    ("regular/cloud-moon-fill", 354174, 501),
    ("regular/cloud-plus", 354675, 747),
    ("regular/cloud-plus-fill", 355422, 456),
    ("regular/cloud-rain", 355878, 684),
    ("regular/cloud-rain-fill", 356562, 562),
    ("regular/cloud-rain-heavy", 357124, 690),
    ("regular/cloud-rain-heavy-fill", 357814, 568),
    ("regular/cloud-slash", 358382, 670),
    ("regular/cloud-slash-fill", 359052, 426),
    ("regular/cloud-sleet", 359478, 1393),
    ("regular/cloud-sleet-fill", 360871, 1266),
    ("regular/cloud-snow", 362137, 1650),
    ("regular/cloud-snow-fill", 363787, 1509),
    ("regular/cloud-sun", 365296, 778),
    ("regular/cloud-sun-fill", 366074, 632),
    ("regular/cloud-upload", 366706, 806),
    ("regular/cloud-upload-fill", 367512, 520),
    ("regular/clouds", 368032, 559),
    ("regular/clouds-fill", 368591, 356),
    ("regular/cloudy", 368947, 370),
    ("regular/cloudy-fill", 369317, 239),
    ("regular/code", 369556, 337),
    ("regular/code-slash", 369893, 455),
    ("regular/code-square", 370348, 532),
    ("regular/coin", 370880, 776),
    ("regular/collection", 371656, 405),
    ("regular/collection-fill", 372061, 364),
    ("regular/collection-play", 372425, 534),
    ("regular/collection-play-fill", 372959, 438),
    ("regular/columns", 373397, 271),
    ("regular/columns-gap", 373668, 472),
    ("regular/command", 374140, 421),
    ("regular/compass", 374561, 356),
    ("regular/compass-fill", 374917, 307),
    ("regular/cone", 375224, 236),
    ("regular/cone-striped", 375460, 533),
    ("regular/controller", 375993, 1667),
    ("regular/cookie", 377660, 693),
    ("regular/copy", 378353, 406),
    ("regular/cpu", 378759, 887),
    ("regular/cpu-fill", 379646, 795),
    ("regular/credit-card", 380441, 383),
    ("regular/credit-card-2-back", 380824, 407),
    ("regular/credit-card-2-back-fill", 381231, 326),
    ("regular/credit-card-2-front", 381557, 680),
    ("regular/credit-card-2-front-fill", 382237, 497),
    ("regular/credit-card-fill", 382734, 305),
    ("regular/crop", 383039, 351),
    ("regular/crosshair", 383390, 544),
    ("regular/crosshair2", 383934, 609),
    ("regular/css", 384543, 1552),
    ("regular/cup", 386095, 470),
    ("regular/cup-fill", 386565, 384),
    ("regular/cup-hot", 386949, 2203),
    ("regular/cup-hot-fill", 389152, 2113),
    ("regular/cup-straw", 391265, 1081),
    ("regular/currency-bitcoin", 392346, 840),
    ("regular/currency-dollar", 393186, 645),
    ("regular/currency-euro", 393831, 494),
    ("regular/currency-exchange", 394325, 1031),
    ("regular/currency-pound", 395356, 504),
    ("regular/currency-rupee", 395860, 371),
    ("regular/currency-yen", 396231, 310),
    ("regular/cursor", 396541, 356),
    ("regular/cursor-fill", 396897, 295),
    ("regular/cursor-text", 397192, 694),
    ("regular/dash", 397886, 200),
    ("regular/dash-circle", 398086, 289),
    ("regular/dash-circle-dotted", 398375, 1662),
    ("regular/dash-circle-fill", 400037, 231),
    ("regular/dash-lg", 400268, 225),
    ("regular/dash-square", 400493, 360),
    ("regular/dash-square-dotted", 400853, 1435),
    ("regular/dash-square-fill", 402288, 268),
    ("regular/database", 402556, 1211),
    ("regular/database-add", 403767, 1257),
    ("regular/database-check", 405024, 1293),
    ("regular/database-dash", 406317, 1214),
    ("regular/database-down", 407531, 1305),
    ("regular/database-exclamation", 408836, 1276),
    ("regular/database-fill", 410112, 1097),
    ("regular/database-fill-add", 411209, 1096),
    ("regular/database-fill-check", 412305, 1132),
    ("regular/database-fill-dash", 413437, 1053),
    ("regular/database-fill-down", 414490, 1144),
    ("regular/database-fill-exclamation", 415634, 1130),
    ("regular/database-fill-gear", 416764, 1569),
    ("regular/database-fill-lock", 418333, 1152),
    ("regular/database-fill-slash", 419485, 1127),
    ("regular/database-fill-up", 420612, 1143),
    ("regular/database-fill-x", 421755, 1193),
    ("regular/database-gear", 422948, 1730),
    ("regular/database-lock", 424678, 1239),
    ("regular/database-slash", 425917, 1288),
    ("regular/database-up", 427205, 1304),
    ("regular/database-x", 428509, 1339),
    ("regular/device-hdd", 429848, 736),
    ("regular/device-hdd-fill", 430584, 644),
    ("regular/device-ssd", 431228, 660),
    ("regular/device-ssd-fill", 431888, 588),
    ("regular/diagram-2", 432476, 789),
    ("regular/diagram-2-fill", 433265, 547),
    ("regular/diagram-3", 433812, 993),
    ("regular/diagram-3-fill", 434805, 668),
    ("regular/diamond", 435473, 420),
    ("regular/diamond-fill", 435893, 312),
    ("regular/diamond-half", 436205, 389),
    ("regular/dice-1", 436594, 318),
    ("regular/dice-1-fill", 436912, 262),
    ("regular/dice-2", 437174, 381),
    ("regular/dice-2-fill", 437555, 306),
    ("regular/dice-3", 437861, 422),
    ("regular/dice-3-fill", 438283, 344),
    ("regular/dice-4", 438627, 462),
    ("regular/dice-4-fill", 439089, 389),
    ("regular/dice-5", 439478, 502),
    ("regular/dice-5-fill", 439980, 431),
    ("regular/dice-6", 440411, 542),
    ("regular/dice-6-fill", 440953, 474),
    ("regular/disc", 441427, 405),
    ("regular/disc-fill", 441832, 340),
    ("regular/discord", 442172, 1149),
    ("regular/display", 443321, 570),
    ("regular/display-fill", 443891, 277),
    ("regular/displayport", 444168, 378),
    ("regular/displayport-fill", 444546, 345),
    ("regular/distribute-horizontal", 444891, 387),
    ("regular/distribute-vertical", 445278, 381),
    ("regular/door-closed", 445659, 288),
    ("regular/door-closed-fill", 445947, 268),
    ("regular/door-open", 446215, 428),
    ("regular/door-open-fill", 446643, 368),
    ("regular/dot", 447011, 185),
    ("regular/download", 447196, 422),
    ("regular/dpad", 447618, 1085),
    ("regular/dpad-fill", 448703, 811),
    ("regular/dribbble", 449514, 997),
    ("regular/dropbox", 450511, 366),
    ("regular/droplet", 450877, 607),
    ("regular/droplet-fill", 451484, 358),
    ("regular/droplet-half", 451842, 624),
    ("regular/duffle", 452466, 1161),
    ("regular/duffle-fill", 453627, 1053),
    ("regular/ear", 454680, 634),
    ("regular/ear-fill", 455314, 485),
    ("regular/earbuds", 455799, 868),
    ("regular/easel", 456667, 405),
    ("regular/easel-fill", 457072, 379),
    ("regular/easel2", 457451, 484),
    ("regular/easel2-fill", 457935, 439),
    ("regular/easel3", 458374, 338),
    ("regular/easel3-fill", 458712, 276),
    ("regular/egg", 458988, 402),
    ("regular/egg-fill", 459390, 198),
    ("regular/egg-fried", 459588, 547),
    ("regular/eject", 460135, 365),
    ("regular/eject-fill", 460500, 325),
    ("regular/emoji-angry", 460825, 695),
    ("regular/emoji-angry-fill", 461520, 676),
    ("regular/emoji-astonished", 462196, 876),
    ("regular/emoji-astonished-fill", 463072, 787),
    ("regular/emoji-dizzy", 463859, 630),
    ("regular/emoji-dizzy-fill", 464489, 585),
    ("regular/emoji-expressionless", 465074, 419),
    ("regular/emoji-expressionless-fill", 465493, 319),
    ("regular/emoji-frown", 465812, 531),
    ("regular/emoji-frown-fill", 466343, 482),
    ("regular/emoji-grimace", 466825, 775),
    ("regular/emoji-grimace-fill", 467600, 777),
    ("regular/emoji-grin", 468377, 957),
    ("regular/emoji-grin-fill", 469334, 914),
    ("regular/emoji-heart-eyes", 470248, 645),
    ("regular/emoji-heart-eyes-fill", 470893, 603),
    ("regular/emoji-kiss", 471496, 1105),
    ("regular/emoji-kiss-fill", 472601, 1157),
    ("regular/emoji-laughing", 473758, 456),
    ("regular/emoji-laughing-fill", 474214, 560),
    ("regular/emoji-neutral", 474774, 423),
    ("regular/emoji-neutral-fill", 475197, 382),
    ("regular/emoji-smile", 475579, 525),
    ("regular/emoji-smile-fill", 476104, 482),
    ("regular/emoji-smile-upside-down", 476586, 543),
    ("regular/emoji-smile-upside-down-fill", 477129, 501),
    ("regular/emoji-sunglasses", 477630, 650),
    ("regular/emoji-sunglasses-fill", 478280, 600),
    ("regular/emoji-surprise", 478880, 401),
    ("regular/emoji-surprise-fill", 479281, 357),
    ("regular/emoji-tear", 479638, 905),
    ("regular/emoji-tear-fill", 480543, 846),
    ("regular/emoji-wink", 481389, 631),
    ("regular/emoji-wink-fill", 482020, 563),
    ("regular/envelope", 482583, 421),
    ("regular/envelope-arrow-down", 483004, 570),
    ("regular/envelope-arrow-down-fill", 483574, 625),
    ("regular/envelope-arrow-up", 484199, 578),
    ("regular/envelope-arrow-up-fill", 484777, 633),
    ("regular/envelope-at", 485410, 1050),
    ("regular/envelope-at-fill", 486460, 1091),
    ("regular/envelope-check", 487551, 575),
    ("regular/envelope-check-fill", 488126, 626),
    ("regular/envelope-dash", 488752, 493),
    ("regular/envelope-dash-fill", 489245, 544),
    ("regular/envelope-exclamation", 489789, 517),
    ("regular/envelope-exclamation-fill", 490306, 568),
    ("regular/envelope-fill", 490874, 349),
    ("regular/envelope-heart", 491223, 574),
    ("regular/envelope-heart-fill", 491797, 702),
    ("regular/envelope-open", 492499, 518),
    ("regular/envelope-open-fill", 493017, 420),
    ("regular/envelope-open-heart", 493437, 663),
    ("regular/envelope-open-heart-fill", 494100, 750),
    ("regular/envelope-paper", 494850, 578),
    ("regular/envelope-paper-fill", 495428, 496),
    ("regular/envelope-paper-heart", 495924, 681),
    ("regular/envelope-paper-heart-fill", 496605, 556),
    ("regular/envelope-plus", 497161, 539),
    ("regular/envelope-plus-fill", 497700, 590),
    ("regular/envelope-slash", 498290, 580),
    ("regular/envelope-slash-fill", 498870, 631),
    ("regular/envelope-x", 499501, 618),
    ("regular/envelope-x-fill", 500119, 669),
    ("regular/eraser", 500788, 478),
    ("regular/eraser-fill", 501266, 398),
    ("regular/escape", 501664, 366),
    ("regular/ethernet", 502030, 993),
    ("regular/ev-front", 503023, 1129),
    ("regular/ev-front-fill", 504152, 805),
    ("regular/ev-station", 504957, 708),
    ("regular/ev-station-fill", 505665, 657),
    ("regular/exclamation", 506322, 252),
    ("regular/exclamation-circle", 506574, 341),
    ("regular/exclamation-circle-fill", 506915, 318),
    ("regular/exclamation-diamond", 507233, 548),
    ("regular/exclamation-diamond-fill", 507781, 429),
    ("regular/exclamation-lg", 508210, 247),
    ("regular/exclamation-octagon", 508457, 553),
    ("regular/exclamation-octagon-fill", 509010, 517),
    ("regular/exclamation-square", 509527, 412),
    ("regular/exclamation-square-fill", 509939, 354),
    ("regular/exclamation-triangle", 510293, 638),
    ("regular/exclamation-triangle-fill", 510931, 397),
    ("regular/exclude", 511328, 291),
    ("regular/explicit", 511619, 430),
    ("regular/explicit-fill", 512049, 319),
    ("regular/exposure", 512368, 350),
    ("regular/eye", 512718, 519),
    ("regular/eye-fill", 513237, 295),
    ("regular/eye-slash", 513532, 797),
    ("regular/eye-slash-fill", 514329, 506),
    ("regular/eyedropper", 514835, 459),
    ("regular/eyeglasses", 515294, 403),
    ("regular/facebook", 515697, 435),
    ("regular/fan", 516132, 1233),
    ("regular/fast-forward", 517365, 433),
    ("regular/fast-forward-btn", 517798, 450),
    ("regular/fast-forward-btn-fill", 518248, 406),
    ("regular/fast-forward-circle", 518654, 417),
    ("regular/fast-forward-circle-fill", 519071, 353),
    ("regular/fast-forward-fill", 519424, 396),
    ("regular/feather", 519820, 1164),
    ("regular/feather2", 520984, 383),
    ("regular/file", 521367, 281),
    ("regular/file-arrow-down", 521648, 443),
    ("regular/file-arrow-down-fill", 522091, 366),
    ("regular/file-arrow-up", 522457, 445),
    ("regular/file-arrow-up-fill", 522902, 348),
    ("regular/file-bar-graph", 523250, 543),
    ("regular/file-bar-graph-fill", 523793, 473),
    ("regular/file-binary", 524266, 700),
    ("regular/file-binary-fill", 524966, 618),
    ("regular/file-break", 525584, 367),
    ("regular/file-break-fill", 525951, 276),
    ("regular/file-check", 526227, 426),
    ("regular/file-check-fill", 526653, 332),
    ("regular/file-code", 526985, 490),
    ("regular/file-code-fill", 527475, 418),
    ("regular/file-diff", 527893, 468),
    ("regular/file-diff-fill", 528361, 356),
    ("regular/file-earmark", 528717, 294),
    ("regular/file-earmark-arrow-down", 529011, 446),
    ("regular/file-earmark-arrow-down-fill", 529457, 430),
    ("regular/file-earmark-arrow-up", 529887, 444),
    ("regular/file-earmark-arrow-up-fill", 530331, 422),
    ("regular/file-earmark-bar-graph", 530753, 568),
    ("regular/file-earmark-bar-graph-fill", 531321, 549),
    ("regular/file-earmark-binary", 531870, 701),
    ("regular/file-earmark-binary-fill", 532571, 699),
    ("regular/file-earmark-break", 533270, 358),
    ("regular/file-earmark-break-fill", 533628, 347),
    ("regular/file-earmark-check", 533975, 424),
    ("regular/file-earmark-check-fill", 534399, 409),
    ("regular/file-earmark-code", 534808, 544),
    ("regular/file-earmark-code-fill", 535352, 498),
    ("regular/file-earmark-diff", 535850, 486),
    ("regular/file-earmark-diff-fill", 536336, 468),
    ("regular/file-earmark-easel", 536804, 636),
    ("regular/file-earmark-easel-fill", 537440, 633),
    ("regular/file-earmark-excel", 538073, 493),
    ("regular/file-earmark-excel-fill", 538566, 474),
    ("regular/file-earmark-fill", 539040, 289),
    ("regular/file-earmark-font", 539329, 504),
    ("regular/file-earmark-font-fill", 539833, 481),
    ("regular/file-earmark-image", 540314, 406),
    ("regular/file-earmark-image-fill", 540720, 508),
    ("regular/file-earmark-lock", 541228, 682),
    ("regular/file-earmark-lock-fill", 541910, 675),
    ("regular/file-earmark-lock2", 542585, 479),
    ("regular/file-earmark-lock2-fill", 543064, 475),
    ("regular/file-earmark-medical", 543539, 596),
    ("regular/file-earmark-medical-fill", 544135, 581),
    ("regular/file-earmark-minus", 544716, 374),
    ("regular/file-earmark-minus-fill", 545090, 343),
    ("regular/file-earmark-music", 545433, 555),
    ("regular/file-earmark-music-fill", 545988, 548),
    ("regular/file-earmark-pdf", 546536, 1535),
    ("regular/file-earmark-pdf-fill", 548071, 1582),
    ("regular/file-earmark-person", 549653, 356),
    ("regular/file-earmark-person-fill", 550009, 410),
    ("regular/file-earmark-play", 550419, 416),
    ("regular/file-earmark-play-fill", 550835, 401),
    ("regular/file-earmark-plus", 551236, 424),
    ("regular/file-earmark-plus-fill", 551660, 394),
    ("regular/file-earmark-post", 552054, 453),
    ("regular/file-earmark-post-fill", 552507, 424),
    ("regular/file-earmark-ppt", 552931, 426),
    ("regular/file-earmark-ppt-fill", 553357, 421),
    ("regular/file-earmark-richtext", 553778, 609),
    ("regular/file-earmark-richtext-fill", 554387, 558),
    ("regular/file-earmark-ruled", 554945, 353),
    ("regular/file-earmark-ruled-fill", 555298, 342),
    ("regular/file-earmark-slides", 555640, 613),
    ("regular/file-earmark-slides-fill", 556253, 611),
    ("regular/file-earmark-spreadsheet", 556864, 385),
    ("regular/file-earmark-spreadsheet-fill", 557249, 387),
    ("regular/file-earmark-text", 557636, 468),
    ("regular/file-earmark-text-fill", 558104, 442),
    ("regular/file-earmark-word", 558546, 507),
    ("regular/file-earmark-word-fill", 559053, 490),
    ("regular/file-earmark-x", 559543, 481),
    ("regular/file-earmark-x-fill", 560024, 474),
    ("regular/file-earmark-zip", 560498, 573),
    ("regular/file-earmark-zip-fill", 561071, 604),
    ("regular/file-easel", 561675, 618),
    ("regular/file-easel-fill", 562293, 555),
    ("regular/file-excel", 562848, 491),
    ("regular/file-excel-fill", 563339, 393),
    ("regular/file-fill", 563732, 238),
    ("regular/file-font", 563970, 491),
    ("regular/file-font-fill", 564461, 403),
    ("regular/file-image", 564864, 390),
    ("regular/file-image-fill", 565254, 438),
    ("regular/file-lock", 565692, 685),
    ("regular/file-lock-fill", 566377, 597),
    ("regular/file-lock2", 566974, 476),
    ("regular/file-lock2-fill", 567450, 397),
    ("regular/file-medical", 567847, 577),
    ("regular/file-medical-fill", 568424, 505),
    ("regular/file-minus", 568929, 361),
    ("regular/file-minus-fill", 569290, 265),
    ("regular/file-music", 569555, 547),
    ("regular/file-music-fill", 570102, 473),
    ("regular/file-pdf", 570575, 1516),
    ("regular/file-pdf-fill", 572091, 1510),
    ("regular/file-person", 573601, 338),
    ("regular/file-person-fill", 573939, 357),
    ("regular/file-play", 574296, 401),
    ("regular/file-play-fill", 574697, 323),
    ("regular/file-plus", 575020, 393),
    ("regular/file-plus-fill", 575413, 316),
    ("regular/file-post", 575729, 440),
    ("regular/file-post-fill", 576169, 345),
    ("regular/file-ppt", 576514, 404),
    ("regular/file-ppt-fill", 576918, 348),
    ("regular/file-richtext", 577266, 555),
    ("regular/file-richtext-fill", 577821, 479),
    ("regular/file-ruled", 578300, 356),
    ("regular/file-ruled-fill", 578656, 295),
    ("regular/file-slides", 578951, 593),
    ("regular/file-slides-fill", 579544, 531),
    ("regular/file-spreadsheet", 580075, 400),
    ("regular/file-spreadsheet-fill", 580475, 339),
    ("regular/file-text", 580814, 472),
    ("regular/file-text-fill", 581286, 397),
    ("regular/file-word", 581683, 510),
    ("regular/file-word-fill", 582193, 412),
    ("regular/file-x", 582605, 487),
    ("regular/file-x-fill", 583092, 395),
    ("regular/file-zip", 583487, 566),
    ("regular/file-zip-fill", 584053, 528),
    ("regular/files", 584581, 381),
    ("regular/files-alt", 584962, 350),
    ("regular/filetype-aac", 585312, 1018),
    ("regular/filetype-ai", 586330, 436),
    ("regular/filetype-bmp", 586766, 1109),
    ("regular/filetype-cs", 587875, 1464),
    ("regular/filetype-css", 589339, 2093),
    ("regular/filetype-csv", 591432, 1508),
    ("regular/filetype-doc", 592940, 1604),
    ("regular/filetype-docx", 594544, 1708),
    ("regular/filetype-exe", 596252, 570),
    ("regular/filetype-gif", 596822, 931),
    ("regular/filetype-heic", 597753, 949),
    ("regular/filetype-html", 598702, 547),
    ("regular/filetype-java", 599249, 787),
    ("regular/filetype-jpg", 600036, 1299),
    ("regular/filetype-js", 601335, 1192),
    ("regular/filetype-json", 602527, 1750),
    ("regular/filetype-jsx", 604277, 1262),
    ("regular/filetype-key", 605539, 553),
    ("regular/filetype-m4p", 606092, 808),
    ("regular/filetype-md", 606900, 705),
    ("regular/filetype-mdx", 607605, 830),
    ("regular/filetype-mov", 608435, 952),
    ("regular/filetype-mp3", 609387, 1379),
    ("regular/filetype-mp4", 610766, 845),
    ("regular/filetype-otf", 611611, 904),
    ("regular/filetype-pdf", 612515, 932),
    ("regular/filetype-php", 613447, 889),
    ("regular/filetype-png", 614336, 1194),
    ("regular/filetype-ppt", 615530, 875),
    ("regular/filetype-pptx", 616405, 937),
    ("regular/filetype-psd", 617342, 1505),
    ("regular/filetype-py", 618847, 603),
    ("regular/filetype-raw", 619450, 765),
    ("regular/filetype-rb", 620215, 990),
    ("regular/filetype-sass", 621205, 2335),
    ("regular/filetype-scss", 623540, 2757),
    ("regular/filetype-sh", 626297, 1026),
    ("regular/filetype-sql", 627323, 1530),
    ("regular/filetype-svg", 628853, 1557),
    ("regular/filetype-tiff", 630410, 497),
    ("regular/filetype-tsx", 630907, 1127),
    ("regular/filetype-ttf", 632034, 423),
    ("regular/filetype-txt", 632457, 524),
    ("regular/filetype-wav", 632981, 605),
    ("regular/filetype-woff", 633586, 1017),
    ("regular/filetype-xls", 634603, 1129),
    ("regular/filetype-xlsx", 635732, 1200),
    ("regular/filetype-xml", 636932, 558),
    ("regular/filetype-yml", 637490, 527),
    ("regular/film", 638017, 354),
    ("regular/filter", 638371, 327),
    ("regular/filter-circle", 638698, 414),
    ("regular/filter-circle-fill", 639112, 351),
    ("regular/filter-left", 639463, 330),
    ("regular/filter-right", 639793, 332),
    ("regular/filter-square", 640125, 487),
    ("regular/filter-square-fill", 640612, 387),
    ("regular/fingerprint", 640999, 2093),
    ("regular/fire", 643092, 424),
    ("regular/flag", 643516, 1003),
    ("regular/flag-fill", 644519, 652),
    ("regular/flask", 645171, 518),
    ("regular/flask-fill", 645689, 814),
    ("regular/flask-florence", 646503, 380),
    ("regular/flask-florence-fill", 646883, 581),
    ("regular/floppy", 647464, 645),
    ("regular/floppy-fill", 648109, 522),
    ("regular/floppy2", 648631, 606),
    ("regular/floppy2-fill", 649237, 401),
    ("regular/flower1", 649638, 2977),
    ("regular/flower2", 652615, 862),
    ("regular/flower3", 653477, 1691),
    ("regular/folder", 655168, 527),
    ("regular/folder-check", 655695, 635),
    ("regular/folder-fill", 656330, 428),
    ("regular/folder-minus", 656758, 570),
    ("regular/folder-plus", 657328, 621),
    ("regular/folder-symlink", 657949, 708),
    ("regular/folder-symlink-fill", 658657, 595),
    ("regular/folder-x", 659252, 684),
    ("regular/folder2", 659936, 460),
    ("regular/folder2-open", 660396, 619),
    ("regular/fonts", 661015, 348),
    ("regular/fork-knife", 661363, 688),
    ("regular/forward", 662051, 482),
    ("regular/forward-fill", 662533, 276),
    ("regular/front", 662809, 322),
    ("regular/fuel-pump", 663131, 682),
    ("regular/fuel-pump-diesel", 663813, 943),
    ("regular/fuel-pump-diesel-fill", 664756, 909),
    ("regular/fuel-pump-fill", 665665, 628),
    ("regular/fullscreen", 666293, 536),
    ("regular/fullscreen-exit", 666829, 540),
    ("regular/funnel", 667369, 397),
    ("regular/funnel-fill", 667766, 310),
    ("regular/gear", 668076, 1507),
    ("regular/gear-fill", 669583, 811),
    ("regular/gear-wide", 670394, 1075),
    ("regular/gear-wide-connected", 671469, 1244),
    ("regular/gem", 672713, 479),
    ("regular/gender-ambiguous", 673192, 432),
    ("regular/gender-female", 673624, 314),
    ("regular/gender-male", 673938, 307),
    ("regular/gender-neuter", 674245, 269),
    ("regular/gender-trans", 674514, 643),
    ("regular/geo", 675157, 920),
    ("regular/geo-alt", 676077, 463),
    ("regular/geo-alt-fill", 676540, 234),
    ("regular/geo-fill", 676774, 893),
    ("regular/gift", 677667, 555),
    ("regular/gift-fill", 678222, 497),
    ("regular/git", 678719, 511),
    ("regular/github", 679230, 708),
    ("regular/gitlab", 679938, 471),
    ("regular/globe", 680409, 1196),
    ("regular/globe-americas", 681605, 717),
    ("regular/globe-americas-fill", 682322, 611),
    ("regular/globe-asia-australia", 682933, 1285),
    ("regular/globe-asia-australia-fill", 684218, 1256),
    ("regular/globe-central-south-asia", 685474, 800),
    ("regular/globe-central-south-asia-fill", 686274, 844),
    ("regular/globe-europe-africa", 687118, 826),
    ("regular/globe-europe-africa-fill", 687944, 758),
    ("regular/globe2", 688702, 1618),
    ("regular/google", 690320, 490),
    ("regular/google-play", 690810, 389),
    ("regular/gpu-card", 691199, 566),
    ("regular/graph-down", 691765, 359),
    ("regular/graph-down-arrow", 692124, 401),
    ("regular/graph-up", 692525, 358),
    ("regular/graph-up-arrow", 692883, 399),
    ("regular/grid", 693282, 856),
    ("regular/grid-1x2", 694138, 389),
    ("regular/grid-1x2-fill", 694527, 357),
    ("regular/grid-3x2", 694884, 389),
    ("regular/grid-3x2-gap", 695273, 628),
    ("regular/grid-3x2-gap-fill", 695901, 561),
    ("regular/grid-3x3", 696462, 428),
    ("regular/grid-3x3-gap", 696890, 875),
    ("regular/grid-3x3-gap-fill", 697765, 764),
    ("regular/grid-fill", 698529, 532),
    ("regular/grip-horizontal", 699061, 475),
    ("regular/grip-vertical", 699536, 475),
    ("regular/h-circle", 700011, 277),
    ("regular/h-circle-fill", 700288, 246),
    ("regular/h-square", 700534, 364),
    ("regular/h-square-fill", 700898, 283),
    ("regular/hammer", 701181, 490),
    ("regular/hand-index", 701671, 1073),
    ("regular/hand-index-fill", 702744, 576),
    ("regular/hand-index-thumb", 703320, 1048),
    ("regular/hand-index-thumb-fill", 704368, 555),
    ("regular/hand-thumbs-down", 704923, 1563),
    ("regular/hand-thumbs-down-fill", 706486, 829),
    ("regular/hand-thumbs-up", 707315, 1591),
    ("regular/hand-thumbs-up-fill", 708906, 825),
    ("regular/handbag", 709731, 512),
    ("regular/handbag-fill", 710243, 391),
    ("regular/hash", 710634, 815),
    ("regular/hdd", 711449, 578),
    ("regular/hdd-fill", 712027, 406),
    ("regular/hdd-network", 712433, 595),
    ("regular/hdd-network-fill", 713028, 430),
    ("regular/hdd-rack", 713458, 600),
    ("regular/hdd-rack-fill", 714058, 445),
    ("regular/hdd-stack", 714503, 597),
    ("regular/hdd-stack-fill", 715100, 429),
    ("regular/hdmi", 715529, 416),
    ("regular/hdmi-fill", 715945, 377),
    ("regular/headphones", 716322, 303),
    ("regular/headset", 716625, 391),
    ("regular/headset-vr", 717016, 502),
    ("regular/heart", 717518, 458),
    ("regular/heart-arrow", 717976, 492),
    ("regular/heart-fill", 718468, 241),
    ("regular/heart-half", 718709, 368),
    ("regular/heart-pulse", 719077, 806),
    ("regular/heart-pulse-fill", 719883, 542),
    ("regular/heartbreak", 720425, 649),
    ("regular/heartbreak-fill", 721074, 290),
    ("regular/hearts", 721364, 385),
    ("regular/heptagon", 721749, 437),
    ("regular/heptagon-fill", 722186, 389),
    ("regular/heptagon-half", 722575, 413),
    ("regular/hexagon", 722988, 331),
    ("regular/hexagon-fill", 723319, 316),
    ("regular/hexagon-half", 723635, 319),
    ("regular/highlighter", 723954, 592),
    ("regular/highlights", 724546, 397),
    ("regular/hospital", 724943, 1115),
    ("regular/hospital-fill", 726058, 1067),
    ("regular/hourglass", 727125, 700),
    ("regular/hourglass-bottom", 727825, 619),
    ("regular/hourglass-split", 728444, 680),
    ("regular/hourglass-top", 729124, 617),
    ("regular/house", 729741, 415),
    ("regular/house-add", 730156, 542),
    ("regular/house-add-fill", 730698, 544),
    ("regular/house-check", 731242, 556),
    ("regular/house-check-fill", 731798, 580),
    ("regular/house-dash", 732378, 477),
    ("regular/house-dash-fill", 732855, 501),
    ("regular/house-door", 733356, 443),
    ("regular/house-door-fill", 733799, 420),
    ("regular/house-down", 734219, 568),
    ("regular/house-down-fill", 734787, 592),
    ("regular/house-exclamation", 735379, 539),
    ("regular/house-exclamation-fill", 735918, 563),
    ("regular/house-fill", 736481, 391),
    ("regular/house-gear", 736872, 993),
    ("regular/house-gear-fill", 737865, 1137),
    ("regular/house-heart", 739002, 506),
    ("regular/house-heart-fill", 739508, 467),
    ("regular/house-lock", 739975, 518),
    ("regular/house-lock-fill", 740493, 571),
    ("regular/house-slash", 741064, 547),
    ("regular/house-slash-fill", 741611, 571),
    ("regular/house-up", 742182, 568),
    ("regular/house-up-fill", 742750, 592),
    ("regular/house-x", 743342, 603),
    ("regular/house-x-fill", 743945, 627),
    ("regular/houses", 744572, 583),
    ("regular/houses-fill", 745155, 535),
    ("regular/hr", 745690, 346),
    ("regular/hurricane", 746036, 343),
    ("regular/hypnotize", 746379, 1342),
    ("regular/image", 747721, 402),
    ("regular/image-alt", 748123, 311),
    ("regular/image-fill", 748434, 382),
    ("regular/images", 748816, 516),
    ("regular/inbox", 749332, 560),
    ("regular/inbox-fill", 749892, 462),
    ("regular/inboxes", 750354, 865),
    ("regular/inboxes-fill", 751219, 666),
    ("regular/incognito", 751885, 969),
    ("regular/indent", 752854, 399),
    ("regular/infinity", 753253, 381),
    ("regular/info", 753634, 371),
    ("regular/info-circle", 754005, 460),
    ("regular/info-circle-fill", 754465, 427),
    ("regular/info-lg", 754892, 402),
    ("regular/info-square", 755294, 531),
    ("regular/info-square-fill", 755825, 452),
    ("regular/input-cursor", 756277, 398),
    ("regular/input-cursor-text", 756675, 876),
    ("regular/instagram", 757551, 1596),
    ("regular/intersect", 759147, 397),
    ("regular/javascript", 759544, 942),
    ("regular/journal", 760486, 493),
    ("regular/journal-album", 760979, 631),
    ("regular/journal-arrow-down", 761610, 675),
    ("regular/journal-arrow-up", 762285, 677),
    ("regular/journal-bookmark", 762962, 649),
    ("regular/journal-bookmark-fill", 763611, 605),
    ("regular/journal-check", 764216, 658),
    ("regular/journal-code", 764874, 763),
    ("regular/journal-medical", 765637, 864),
    ("regular/journal-minus", 766501, 593),
    ("regular/journal-plus", 767094, 643),
    ("regular/journal-richtext", 767737, 809),
    ("regular/journal-text", 768546, 748),
    ("regular/journal-x", 769294, 719),
    ("regular/journals", 770013, 579),
    ("regular/joystick", 770592, 591),
    ("regular/justify", 771183, 410),
    ("regular/justify-left", 771593, 413),
    ("regular/justify-right", 772006, 415),
    ("regular/kanban", 772421, 513),
    ("regular/kanban-fill", 772934, 430),
    ("regular/key", 773364, 628),
    ("regular/key-fill", 773992, 283),
    ("regular/keyboard", 774275, 1856),
    ("regular/keyboard-fill", 776131, 1831),
    ("regular/ladder", 777962, 299),
    ("regular/lamp", 778261, 1140),
    ("regular/lamp-fill", 779401, 1078),
    ("regular/laptop", 780479, 311),
    ("regular/laptop-fill", 780790, 266),
    ("regular/layer-backward", 781056, 537),
    ("regular/layer-forward", 781593, 533),
    ("regular/layers", 782126, 439),
    ("regular/layers-fill", 782565, 399),
    ("regular/layers-half", 782964, 363),
    ("regular/layout-sidebar", 783327, 303),
    ("regular/layout-sidebar-inset", 783630, 380),
    ("regular/layout-sidebar-inset-reverse", 784010, 390),
    ("regular/layout-sidebar-reverse", 784400, 314),
    ("regular/layout-split", 784714, 307),
    ("regular/layout-text-sidebar", 785021, 501),
    ("regular/layout-text-sidebar-reverse", 785522, 514),
    ("regular/layout-text-window", 786036, 494),
    ("regular/layout-text-window-reverse", 786530, 503),
    ("regular/layout-three-columns", 787033, 371),
    ("regular/layout-wtf", 787404, 471),
    ("regular/leaf", 787875, 975),
    ("regular/leaf-fill", 788850, 702),
    ("regular/life-preserver", 789552, 529),
    ("regular/lightbulb", 790081, 543),
    ("regular/lightbulb-fill", 790624, 430),
    ("regular/lightbulb-off", 791054, 645),
    ("regular/lightbulb-off-fill", 791699, 519),
    ("regular/lightning", 792218, 383),
    ("regular/lightning-charge", 792601, 394),
    ("regular/lightning-charge-fill", 792995, 311),
    ("regular/lightning-fill", 793306, 294),
    ("regular/line", 793600, 1597),
    ("regular/link", 795197, 387),
    ("regular/link-45deg", 795584, 518),
    ("regular/linkedin", 796102, 666),
    ("regular/list", 796768, 341),
    ("regular/list-check", 797109, 701),
    ("regular/list-columns", 797810, 1119),
    ("regular/list-columns-reverse", 798929, 1117),
    ("regular/list-nested", 800046, 347),
    ("regular/list-ol", 800393, 973),
    ("regular/list-stars", 801366, 1318),
    ("regular/list-task", 802684, 627),
    ("regular/list-ul", 803311, 441),
    ("regular/lock", 803752, 432),
    ("regular/lock-fill", 804184, 339),
    ("regular/luggage", 804523, 737),
    ("regular/luggage-fill", 805260, 674),
    ("regular/lungs", 805934, 1351),
    ("regular/lungs-fill", 807285, 886),
    ("regular/magic", 808171, 742),
    ("regular/magnet", 808913, 274),
    ("regular/magnet-fill", 809187, 222),
    ("regular/mailbox", 809409, 436),
    ("regular/mailbox-flag", 809845, 512),
    ("regular/mailbox2", 810357, 472),
    ("regular/mailbox2-flag", 810829, 478),
    ("regular/map", 811307, 433),
    ("regular/map-fill", 811740, 449),
    ("regular/markdown", 812189, 656),
    ("regular/markdown-fill", 812845, 469),
    ("regular/marker-tip", 813314, 449),
    ("regular/mask", 813763, 276),
    ("regular/mastodon", 814039, 952),
    ("regular/measuring-cup", 814991, 669),
    ("regular/measuring-cup-fill", 815660, 503),
    ("regular/medium", 816163, 483),
    ("regular/megaphone", 816646, 750),
    ("regular/megaphone-fill", 817396, 559),
    ("regular/memory", 817955, 625),
    ("regular/menu-app", 818580, 589),
    ("regular/menu-app-fill", 819169, 514),
    ("regular/menu-button", 819683, 708),
    ("regular/menu-button-fill", 820391, 609),
    ("regular/menu-button-wide", 821000, 777),
    ("regular/menu-button-wide-fill", 821777, 654),
    ("regular/menu-down", 822431, 590),
    ("regular/menu-up", 823021, 588),
    ("regular/messenger", 823609, 586),
    ("regular/meta", 824195, 855),
    ("regular/mic", 825050, 402),
    ("regular/mic-fill", 825452, 356),
    ("regular/mic-mute", 825808, 576),
    ("regular/mic-mute-fill", 826384, 526),
    ("regular/microsoft", 826910, 236),
    ("regular/microsoft-teams", 827146, 768),
    ("regular/minecart", 827914, 433),
    ("regular/minecart-loaded", 828347, 774),
    ("regular/modem", 829121, 584),
    ("regular/modem-fill", 829705, 495),
    ("regular/moisture", 830200, 906),
    ("regular/moon", 831106, 566),
    ("regular/moon-fill", 831672, 394),
    ("regular/moon-stars", 832066, 1154),
    ("regular/moon-stars-fill", 833220, 982),
    ("regular/mortarboard", 834202, 605),
    ("regular/mortarboard-fill", 834807, 492),
    ("regular/motherboard", 835299, 947),
    ("regular/motherboard-fill", 836246, 846),
    ("regular/mouse", 837092, 286),
    ("regular/mouse-fill", 837378, 228),
    ("regular/mouse2", 837606, 391),
    ("regular/mouse2-fill", 837997, 293),
    ("regular/mouse3", 838290, 874),
    ("regular/mouse3-fill", 839164, 623),
    ("regular/music-note", 839787, 335),
    ("regular/music-note-beamed", 840122, 423),
    ("regular/music-note-list", 840545, 555),
    ("regular/music-player", 841100, 495),
    ("regular/music-player-fill", 841595, 376),
    ("regular/newspaper", 841971, 600),
    ("regular/nintendo-switch", 842571, 1314),
    ("regular/node-minus", 843885, 455),
    ("regular/node-minus-fill", 844340, 368),
    ("regular/node-plus", 844708, 500),
    ("regular/node-plus-fill", 845208, 379),
    ("regular/noise-reduction", 845587, 1644),
    ("regular/nut", 847231, 478),
    ("regular/nut-fill", 847709, 352),
    ("regular/nvidia", 848061, 885),
    ("regular/nvme", 848946, 672),
    ("regular/nvme-fill", 849618, 569),
    ("regular/octagon", 850187, 425),
    ("regular/octagon-fill", 850612, 386),
    ("regular/octagon-half", 850998, 414),
    ("regular/openai", 851412, 1628),
    ("regular/opencollective", 853040, 479),
    ("regular/optical-audio", 853519, 630),
    ("regular/optical-audio-fill", 854149, 456),
    ("regular/option", 854605, 330),
    ("regular/outlet", 854935, 765),
    ("regular/p-circle", 855700, 382),
    ("regular/p-circle-fill", 856082, 356),
    ("regular/p-square", 856438, 469),
    ("regular/p-square-fill", 856907, 404),
    ("regular/paint-bucket", 857311, 1439),
    ("regular/palette", 858750, 789),
    ("regular/palette-fill", 859539, 464),
    ("regular/palette2", 860003, 475),
    ("regular/paperclip", 860478, 305),
    ("regular/paragraph", 860783, 259),
    ("regular/pass", 861042, 487),
    ("regular/pass-fill", 861529, 346),
    ("regular/passport", 861875, 499),
    ("regular/passport-fill", 862374, 443),
    ("regular/patch-check", 862817, 1040),
    ("regular/patch-check-fill", 863857, 608),
    ("regular/patch-exclamation", 864465, 1005),
    ("regular/patch-exclamation-fill", 865470, 633),
    ("regular/patch-minus", 866103, 977),
    ("regular/patch-minus-fill", 867080, 545),
    ("regular/patch-plus", 867625, 1027),
    ("regular/patch-plus-fill", 868652, 596),
    ("regular/patch-question", 869248, 1304),
    ("regular/patch-question-fill", 870552, 897),
    ("regular/pause", 871449, 259),
    ("regular/pause-btn", 871708, 468),
    ("regular/pause-btn-fill", 872176, 391),
    ("regular/pause-circle", 872567, 345),
    ("regular/pause-circle-fill", 872912, 358),
    ("regular/pause-fill", 873270, 287),
    ("regular/paypal", 873557, 858),
    ("regular/pc", 874415, 381),
    ("regular/pc-display", 874796, 509),
    ("regular/pc-display-horizontal", 875305, 609),
    ("regular/pc-horizontal", 875914, 404),
    ("regular/pci-card", 876318, 383),
    ("regular/pci-card-network", 876701, 601),
    ("regular/pci-card-sound", 877302, 991),
    ("regular/peace", 878293, 375),
    ("regular/peace-fill", 878668, 327),
    ("regular/pen", 878995, 528),
    ("regular/pen-fill", 879523, 439),
    ("regular/pencil", 879962, 522),
    ("regular/pencil-fill", 880484, 562),
    ("regular/pencil-square", 881046, 575),
    ("regular/pentagon", 881621, 473),
    ("regular/pentagon-fill", 882094, 313),
    ("regular/pentagon-half", 882407, 380),
    ("regular/people", 882787, 698),
    ("regular/people-fill", 883485, 361),
    ("regular/percent", 883846, 404),
    ("regular/perplexity", 884250, 910),
    ("regular/person", 885160, 375),
    ("regular/person-add", 885535, 529),
    ("regular/person-arms-up", 886064, 573),
    ("regular/person-badge", 886637, 478),
    ("regular/person-badge-fill", 887115, 387),
    ("regular/person-bounding-box", 887502, 631),
    ("regular/person-check", 888133, 565),
    ("regular/person-check-fill", 888698, 388),
    ("regular/person-circle", 889086, 344),
    ("regular/person-dash", 889430, 485),
    ("regular/person-dash-fill", 889915, 323),
    ("regular/person-down", 890238, 577),
    ("regular/person-exclamation", 890815, 546),
    ("regular/person-fill", 891361, 222),
    ("regular/person-fill-add", 891583, 431),
    ("regular/person-fill-check", 892014, 467),
    ("regular/person-fill-dash", 892481, 387),
    ("regular/person-fill-down", 892868, 479),
    ("regular/person-fill-exclamation", 893347, 450),
    ("regular/person-fill-gear", 893797, 888),
    ("regular/person-fill-lock", 894685, 409),
    ("regular/person-fill-slash", 895094, 447),
    ("regular/person-fill-up", 895541, 478),
    ("regular/person-fill-x", 896019, 513),
    ("regular/person-gear", 896532, 983),
    ("regular/person-heart", 897515, 302),
    ("regular/person-hearts", 897817, 460),
    ("regular/person-lines-fill", 898277, 403),
    ("regular/person-lock", 898680, 490),
    ("regular/person-plus", 899170, 525),
    ("regular/person-plus-fill", 899695, 374),
    ("regular/person-raised-hand", 900069, 495),
    ("regular/person-rolodex", 900564, 567),
    ("regular/person-slash", 901131, 543),
    ("regular/person-square", 901674, 363),
    ("regular/person-standing", 902037, 396),
    ("regular/person-standing-dress", 902433, 483),
    ("regular/person-up", 902916, 576),
    ("regular/person-vcard", 903492, 581),
    ("regular/person-vcard-fill", 904073, 519),
    ("regular/person-video", 904592, 407),
    ("regular/person-video2", 904999, 459),
    ("regular/person-video3", 905458, 438),
    ("regular/person-walking", 905896, 705),
    ("regular/person-wheelchair", 906601, 607),
    ("regular/person-workspace", 907208, 437),
    ("regular/person-x", 907645, 609),
    ("regular/person-x-fill", 908254, 439),
    ("regular/phone", 908693, 330),
    ("regular/phone-fill", 909023, 251),
    ("regular/phone-flip", 909274, 1114),
    ("regular/phone-landscape", 910388, 345),
    ("regular/phone-landscape-fill", 910733, 265),
    ("regular/phone-vibrate", 910998, 958),
    ("regular/phone-vibrate-fill", 911956, 812),
    ("regular/pie-chart", 912768, 308),
    ("regular/pie-chart-fill", 913076, 272),
    ("regular/piggy-bank", 913348, 1544),
    ("regular/piggy-bank-fill", 914892, 1103),
    ("regular/pin", 915995, 863),
    ("regular/pin-angle", 916858, 986),
    ("regular/pin-angle-fill", 917844, 592),
    ("regular/pin-fill", 918436, 518),
    ("regular/pin-map", 918954, 447),
    ("regular/pin-map-fill", 919401, 420),
    ("regular/pinterest", 919821, 780),
    ("regular/pip", 920601, 419),
    ("regular/pip-fill", 921020, 327),
    ("regular/play", 921347, 278),
    ("regular/play-btn", 921625, 376),
    ("regular/play-btn-fill", 922001, 299),
    ("regular/play-circle", 922300, 341),
    ("regular/play-circle-fill", 922641, 266),
    ("regular/play-fill", 922907, 272),
    ("regular/playstation", 923179, 787),
    ("regular/plug", 923966, 661),
    ("regular/plug-fill", 924627, 612),
    ("regular/plugin", 925239, 526),
    ("regular/plus", 925765, 244),
    ("regular/plus-circle", 926009, 333),
    ("regular/plus-circle-dotted", 926342, 1707),
    ("regular/plus-circle-fill", 928049, 276),
    ("regular/plus-lg", 928325, 267),
    ("regular/plus-slash-minus", 928592, 381),
    ("regular/plus-square", 928973, 404),
    ("regular/plus-square-dotted", 929377, 1476),
    ("regular/plus-square-fill", 930853, 313),
    ("regular/postage", 931166, 674),
    ("regular/postage-fill", 931840, 643),
    ("regular/postage-heart", 932483, 630),
    ("regular/postage-heart-fill", 933113, 699),
    ("regular/postcard", 933812, 616),
    ("regular/postcard-fill", 934428, 525),
    ("regular/postcard-heart", 934953, 547),
    ("regular/postcard-heart-fill", 935500, 514),
    ("regular/power", 936014, 261),
    ("regular/prescription", 936275, 579),
    ("regular/prescription2", 936854, 374),
    ("regular/printer", 937228, 553),
    ("regular/printer-fill", 937781, 418),
    ("regular/projector", 938199, 480),
    ("regular/projector-fill", 938679, 424),
    ("regular/puzzle", 939103, 2542),
    ("regular/puzzle-fill", 941645, 1374),
    ("regular/qr-code", 943019, 545),
    ("regular/qr-code-scan", 943564, 713),
    ("regular/question", 944277, 626),
    ("regular/question-circle", 944903, 715),
    ("regular/question-circle-fill", 945618, 673),
    ("regular/question-diamond", 946291, 922),
    ("regular/question-diamond-fill", 947213, 782),
    ("regular/question-lg", 947995, 654),
    ("regular/question-octagon", 948649, 927),
    ("regular/question-octagon-fill", 949576, 876),
    ("regular/question-square", 950452, 786),
    ("regular/question-square-fill", 951238, 713),
    ("regular/quora", 951951, 699),
    ("regular/quote", 952650, 582),
    ("regular/r-circle", 953232, 408),
    ("regular/r-circle-fill", 953640, 390),
    ("regular/r-square", 954030, 495),
    ("regular/r-square-fill", 954525, 431),
    ("regular/radar", 954956, 396),
    ("regular/radioactive", 955352, 576),
    ("regular/rainbow", 955928, 455),
    ("regular/receipt", 956383, 1719),
    ("regular/receipt-cutoff", 958102, 1223),
    ("regular/reception-0", 959325, 386),
    ("regular/reception-1", 959711, 406),
    ("regular/reception-2", 960117, 426),
    ("regular/reception-3", 960543, 446),
    ("regular/reception-4", 960989, 467),
    ("regular/record", 961456, 212),
    ("regular/record-btn", 961668, 335),
    ("regular/record-btn-fill", 962003, 257),
    ("regular/record-circle", 962260, 268),
    ("regular/record-circle-fill", 962528, 225),
    ("regular/record-fill", 962753, 205),
    ("regular/record2", 962958, 261),
    ("regular/record2-fill", 963219, 266),
    ("regular/recycle", 963485, 758),
    ("regular/reddit", 964243, 984),
    ("regular/regex", 965227, 602),
    ("regular/repeat", 965829, 493),
    ("regular/repeat-1", 966322, 580),
    ("regular/reply", 966902, 761),
    ("regular/reply-all", 967663, 967),
    ("regular/reply-all-fill", 968630, 493),
    ("regular/reply-fill", 969123, 289),
    ("regular/rewind", 969412, 430),
    ("regular/rewind-btn", 969842, 446),
    ("regular/rewind-btn-fill", 970288, 397),
    ("regular/rewind-circle", 970685, 411),
    ("regular/rewind-circle-fill", 971096, 365),
    ("regular/rewind-fill", 971461, 389),
    ("regular/robot", 971850, 996),
    ("regular/rocket", 972846, 1416),
    ("regular/rocket-fill", 974262, 896),
    ("regular/rocket-takeoff", 975158, 1613),
    ("regular/rocket-takeoff-fill", 976771, 1011),
    ("regular/router", 977782, 946),
    ("regular/router-fill", 978728, 868),
    ("regular/rss", 979596, 499),
    ("regular/rss-fill", 980095, 391),
    ("regular/rulers", 980486, 286),
    ("regular/safe", 980772, 799),
    ("regular/safe-fill", 981571, 690),
    ("regular/safe2", 982261, 1041),
    ("regular/safe2-fill", 983302, 959),
    ("regular/save", 984261, 437),
    ("regular/save-fill", 984698, 371),
    ("regular/save2", 985069, 416),
    ("regular/save2-fill", 985485, 351),
    ("regular/scissors", 985836, 415),
    ("regular/scooter", 986251, 489),
    ("regular/screwdriver", 986740, 502),
    ("regular/sd-card", 987242, 633),
    ("regular/sd-card-fill", 987875, 563),
    ("regular/search", 988438, 315),
    ("regular/search-heart", 988753, 423),
    ("regular/search-heart-fill", 989176, 408),
    ("regular/segmented-nav", 989584, 273),
    ("regular/send", 989857, 360),
    ("regular/send-arrow-down", 990217, 608),
    ("regular/send-arrow-down-fill", 990825, 665),
    ("regular/send-arrow-up", 991490, 606),
    ("regular/send-arrow-up-fill", 992096, 663),
    ("regular/send-check", 992759, 552),
    ("regular/send-check-fill", 993311, 601),
    ("regular/send-dash", 993912, 470),
    ("regular/send-dash-fill", 994382, 519),
    ("regular/send-exclamation", 994901, 494),
    ("regular/send-exclamation-fill", 995395, 543),
    ("regular/send-fill", 995938, 390),
    ("regular/send-plus", 996328, 516),
    ("regular/send-plus-fill", 996844, 565),
    ("regular/send-slash", 997409, 557),
    ("regular/send-slash-fill", 997966, 606),
    ("regular/send-x", 998572, 595),
    ("regular/send-x-fill", 999167, 644),
    ("regular/server", 999811, 634),
    ("regular/shadows", 1000445, 464),
    ("regular/share", 1000909, 440),
    ("regular/share-fill", 1001349, 316),
    ("regular/shield", 1001665, 919),
    ("regular/shield-check", 1002584, 1064),
    ("regular/shield-exclamation", 1003648, 1047),
    ("regular/shield-fill", 1004695, 512),
    ("regular/shield-fill-check", 1005207, 639),
    ("regular/shield-fill-exclamation", 1005846, 660),
    ("regular/shield-fill-minus", 1006506, 582),
    ("regular/shield-fill-plus", 1007088, 632),
    ("regular/shield-fill-x", 1007720, 693),
    ("regular/shield-lock", 1008413, 1057),
    ("regular/shield-lock-fill", 1009470, 653),
    ("regular/shield-minus", 1010123, 999),
    ("regular/shield-plus", 1011122, 1048),
    ("regular/shield-shaded", 1012170, 755),
    ("regular/shield-slash", 1012925, 966),
    ("regular/shield-slash-fill", 1013891, 574),
    ("regular/shield-x", 1014465, 1125),
    ("regular/shift", 1015590, 357),
    ("regular/shift-fill", 1015947, 293),
    ("regular/shop", 1016240, 877),
    ("regular/shop-window", 1017117, 854),
    ("regular/shuffle", 1017971, 881),
    ("regular/sign-dead-end", 1018852, 1121),
    ("regular/sign-dead-end-fill", 1019973, 986),
    ("regular/sign-do-not-enter", 1020959, 1456),
    ("regular/sign-do-not-enter-fill", 1022415, 1425),
    ("regular/sign-intersection", 1023840, 500),
    ("regular/sign-intersection-fill", 1024340, 359),
    ("regular/sign-intersection-side", 1024699, 488),
    ("regular/sign-intersection-side-fill", 1025187, 347),
    ("regular/sign-intersection-t", 1025534, 481),
    ("regular/sign-intersection-t-fill", 1026015, 337),
    ("regular/sign-intersection-y", 1026352, 531),
    ("regular/sign-intersection-y-fill", 1026883, 387),
    ("regular/sign-merge-left", 1027270, 658),
    ("regular/sign-merge-left-fill", 1027928, 523),
    ("regular/sign-merge-right", 1028451, 680),
    ("regular/sign-merge-right-fill", 1029131, 516),
    ("regular/sign-no-left-turn", 1029647, 476),
    ("regular/sign-no-left-turn-fill", 1030123, 457),
    ("regular/sign-no-parking", 1030580, 489),
    ("regular/sign-no-parking-fill", 1031069, 465),
    ("regular/sign-no-right-turn", 1031534, 468),
    ("regular/sign-no-right-turn-fill", 1032002, 445),
    ("regular/sign-railroad", 1032447, 932),
    ("regular/sign-railroad-fill", 1033379, 849),
    ("regular/sign-stop", 1034228, 1340),
    ("regular/sign-stop-fill", 1035568, 1246),
    ("regular/sign-stop-lights", 1036814, 611),
    ("regular/sign-stop-lights-fill", 1037425, 482),
    ("regular/sign-turn-left", 1037907, 615),
    ("regular/sign-turn-left-fill", 1038522, 454),
    ("regular/sign-turn-right", 1038976, 614),
    ("regular/sign-turn-right-fill", 1039590, 459),
    ("regular/sign-turn-slight-left", 1040049, 660),
    ("regular/sign-turn-slight-left-fill", 1040709, 511),
    ("regular/sign-turn-slight-right", 1041220, 659),
    ("regular/sign-turn-slight-right-fill", 1041879, 496),
    ("regular/sign-yield", 1042375, 906),
    ("regular/sign-yield-fill", 1043281, 608),
    ("regular/signal", 1043889, 1496),
    ("regular/signpost", 1045385, 333),
    ("regular/signpost-2", 1045718, 450),
    ("regular/signpost-2-fill", 1046168, 432),
    ("regular/signpost-fill", 1046600, 334),
    ("regular/signpost-split", 1046934, 363),
    ("regular/signpost-split-fill", 1047297, 328),
    ("regular/sim", 1047625, 655),
    ("regular/sim-fill", 1048280, 533),
    ("regular/sim-slash", 1048813, 710),
    ("regular/sim-slash-fill", 1049523, 623),
    ("regular/sina-weibo", 1050146, 1297),
    ("regular/skip-backward", 1051443, 439),
    ("regular/skip-backward-btn", 1051882, 483),
    ("regular/skip-backward-btn-fill", 1052365, 418),
    ("regular/skip-backward-circle", 1052783, 449),
    ("regular/skip-backward-circle-fill", 1053232, 385),
    ("regular/skip-backward-fill", 1053617, 396),
    ("regular/skip-end", 1054013, 303),
    ("regular/skip-end-btn", 1054316, 420),
    ("regular/skip-end-btn-fill", 1054736, 331),
    ("regular/skip-end-circle", 1055067, 374),
    ("regular/skip-end-circle-fill", 1055441, 298),
    ("regular/skip-end-fill", 1055739, 280),
    ("regular/skip-forward", 1056019, 441),
    ("regular/skip-forward-btn", 1056460, 481),
    ("regular/skip-forward-btn-fill", 1056941, 404),
    ("regular/skip-forward-circle", 1057345, 449),
    ("regular/skip-forward-circle-fill", 1057794, 371),
    ("regular/skip-forward-fill", 1058165, 400),
    ("regular/skip-start", 1058565, 304),
    ("regular/skip-start-btn", 1058869, 410),
    ("regular/skip-start-btn-fill", 1059279, 344),
    ("regular/skip-start-circle", 1059623, 376),
    ("regular/skip-start-circle-fill", 1059999, 311),
    ("regular/skip-start-fill", 1060310, 280),
    ("regular/skype", 1060590, 1392),
    ("regular/slack", 1061982, 971),
    ("regular/slash", 1062953, 224),
    ("regular/slash-circle", 1063177, 312),
    ("regular/slash-circle-fill", 1063489, 251),
    ("regular/slash-lg", 1063740, 251),
    ("regular/slash-square", 1063991, 384),
    ("regular/slash-square-fill", 1064375, 287),
    ("regular/sliders", 1064662, 485),
    ("regular/sliders2", 1065147, 602),
    ("regular/sliders2-vertical", 1065749, 603),
    ("regular/smartwatch", 1066352, 606),
    ("regular/snapchat", 1066958, 2370),
    ("regular/snow", 1069328, 952),
    ("regular/snow2", 1070280, 1530),
    ("regular/snow3", 1071810, 1104),
    ("regular/sort-alpha-down", 1072914, 524),
    ("regular/sort-alpha-down-alt", 1073438, 545),
    ("regular/sort-alpha-up", 1073983, 517),
    ("regular/sort-alpha-up-alt", 1074500, 538),
    ("regular/sort-down", 1075038, 460),
    ("regular/sort-down-alt", 1075498, 462),
    ("regular/sort-numeric-down", 1075960, 774),
    ("regular/sort-numeric-down-alt", 1076734, 763),
    ("regular/sort-numeric-up", 1077497, 767),
    ("regular/sort-numeric-up-alt", 1078264, 756),
    ("regular/sort-up", 1079020, 453),
    ("regular/sort-up-alt", 1079473, 456),
    ("regular/soundwave", 1079929, 573),
    ("regular/sourceforge", 1080502, 949),
    ("regular/speaker", 1081451, 460),
    ("regular/speaker-fill", 1081911, 384),
    ("regular/speedometer", 1082295, 697),
    ("regular/speedometer2", 1082992, 866),
    ("regular/spellcheck", 1083858, 1143),
    ("regular/spotify", 1085001, 609),
    ("regular/square", 1085610, 284),
    ("regular/square-fill", 1085894, 220),
    ("regular/square-half", 1086114, 260),
    ("regular/stack", 1086374, 606),
    ("regular/stack-overflow", 1086980, 443),
    ("regular/star", 1087423, 623),
    ("regular/star-fill", 1088046, 399),
    ("regular/star-half", 1088445, 617),
    ("regular/stars", 1089062, 998),
    ("regular/steam", 1090060, 826),
    ("regular/stickies", 1090886, 518),
    ("regular/stickies-fill", 1091404, 478),
    ("regular/sticky", 1091882, 416),
    ("regular/sticky-fill", 1092298, 376),
    ("regular/stop", 1092674, 320),
    ("regular/stop-btn", 1092994, 396),
    ("regular/stop-btn-fill", 1093390, 319),
    ("regular/stop-circle", 1093709, 329),
    ("regular/stop-circle-fill", 1094038, 286),
    ("regular/stop-fill", 1094324, 247),
    ("regular/stoplights", 1094571, 568),
    ("regular/stoplights-fill", 1095139, 505),
    ("regular/stopwatch", 1095644, 487),
    ("regular/stopwatch-fill", 1096131, 444),
    ("regular/strava", 1096575, 261),
    ("regular/stripe", 1096836, 568),
    ("regular/subscript", 1097404, 478),
    ("regular/substack", 1097882, 223),
    ("regular/subtract", 1098105, 319),
    ("regular/suit-club", 1098424, 980),
    ("regular/suit-club-fill", 1099404, 367),
    ("regular/suit-diamond", 1099771, 424),
    ("regular/suit-diamond-fill", 1100195, 270),
    ("regular/suit-heart", 1100465, 812),
    ("regular/suit-heart-fill", 1101277, 316),
    ("regular/suit-spade", 1101593, 944),
    ("regular/suit-spade-fill", 1102537, 434),
    ("regular/suitcase", 1102971, 586),
    ("regular/suitcase-fill", 1103557, 462),
    ("regular/suitcase-lg", 1104019, 468),
    ("regular/suitcase-lg-fill", 1104487, 383),
    ("regular/suitcase2", 1104870, 418),
    ("regular/suitcase2-fill", 1105288, 360),
    ("regular/sun", 1105648, 806),
    ("regular/sun-fill", 1106454, 779),
    ("regular/sunglasses", 1107233, 497),
    ("regular/sunrise", 1107730, 685),
    ("regular/sunrise-fill", 1108415, 649),
    ("regular/sunset", 1109064, 686),
    ("regular/sunset-fill", 1109750, 650),
    ("regular/superscript", 1110400, 477),
    ("regular/symmetry-horizontal", 1110877, 344),
    ("regular/symmetry-vertical", 1111221, 344),
    ("regular/table", 1111565, 350),
    ("regular/tablet", 1111915, 331),
    ("regular/tablet-fill", 1112246, 252),
    ("regular/tablet-landscape", 1112498, 341),
    ("regular/tablet-landscape-fill", 1112839, 263),
    ("regular/tag", 1113102, 385),
    ("regular/tag-fill", 1113487, 309),
    ("regular/tags", 1113796, 490),
    ("regular/tags-fill", 1114286, 430),
    ("regular/taxi-front", 1114716, 1264),
    ("regular/taxi-front-fill", 1115980, 907),
    ("regular/telegram", 1116887, 711),
    ("regular/telephone", 1117598, 840),
    ("regular/telephone-fill", 1118438, 521),
    ("regular/telephone-forward", 1118959, 998),
    ("regular/telephone-forward-fill", 1119957, 679),
    ("regular/telephone-inbound", 1120636, 979),
    ("regular/telephone-inbound-fill", 1121615, 660),
    ("regular/telephone-minus", 1122275, 942),
    ("regular/telephone-minus-fill", 1123217, 588),
    ("regular/telephone-outbound", 1123805, 978),
    ("regular/telephone-outbound-fill", 1124783, 659),
    ("regular/telephone-plus", 1125442, 992),
    ("regular/telephone-plus-fill", 1126434, 638),
    ("regular/telephone-x", 1127072, 1077),
    ("regular/telephone-x-fill", 1128149, 722),
    ("regular/tencent-qq", 1128871, 1670),
    ("regular/terminal", 1130541, 454),
    ("regular/terminal-dash", 1130995, 598),
    ("regular/terminal-fill", 1131593, 355),
    ("regular/terminal-plus", 1131948, 644),
    ("regular/terminal-split", 1132592, 648),
    ("regular/terminal-x", 1133240, 723),
    ("regular/text-center", 1133963, 412),
    ("regular/text-indent-left", 1134375, 512),
    ("regular/text-indent-right", 1134887, 495),
    ("regular/text-left", 1135382, 408),
    ("regular/text-paragraph", 1135790, 413),
    ("regular/text-right", 1136203, 411),
    ("regular/text-wrap", 1136614, 475),
    ("regular/textarea", 1137089, 492),
    ("regular/textarea-resize", 1137581, 508),
    ("regular/textarea-t", 1138089, 710),
    ("regular/thermometer", 1138799, 350),
    ("regular/thermometer-half", 1139149, 394),
    ("regular/thermometer-high", 1139543, 394),
    ("regular/thermometer-low", 1139937, 393),
    ("regular/thermometer-snow", 1140330, 816),
    ("regular/thermometer-sun", 1141146, 828),
    ("regular/threads", 1141974, 901),
    ("regular/threads-fill", 1142875, 1061),
    ("regular/three-dots", 1143936, 272),
    ("regular/three-dots-vertical", 1144208, 282),
    ("regular/thunderbolt", 1144490, 429),
    ("regular/thunderbolt-fill", 1144919, 382),
    ("regular/ticket", 1145301, 489),
    ("regular/ticket-detailed", 1145790, 666),
    ("regular/ticket-detailed-fill", 1146456, 529),
    ("regular/ticket-fill", 1146985, 359),
    ("regular/ticket-perforated", 1147344, 640),
    ("regular/ticket-perforated-fill", 1147984, 496),
    ("regular/tiktok", 1148480, 275),
    ("regular/toggle-off", 1148755, 284),
    ("regular/toggle-on", 1149039, 218),
    ("regular/toggle2-off", 1149257, 296),
    ("regular/toggle2-on", 1149553, 276),
    ("regular/toggles", 1149829, 393),
    ("regular/toggles2", 1150222, 431),
    ("regular/tools", 1150653, 922),
    ("regular/tornado", 1151575, 2177),
    ("regular/train-freight-front", 1153752, 915),
    ("regular/train-freight-front-fill", 1154667, 762),
    ("regular/train-front", 1155429, 929),
    ("regular/train-front-fill", 1156358, 728),
    ("regular/train-lightrail-front", 1157086, 1562),
    ("regular/train-lightrail-front-fill", 1158648, 1387),
    ("regular/translate", 1160035, 762),
    ("regular/transparency", 1160797, 692),
    ("regular/trash", 1161489, 539),
    ("regular/trash-fill", 1162028, 441),
    ("regular/trash2", 1162469, 418),
    ("regular/trash2-fill", 1162887, 503),
    ("regular/trash3", 1163390, 656),
    ("regular/trash3-fill", 1164046, 577),
    ("regular/tree", 1164623, 579),
    ("regular/tree-fill", 1165202, 384),
    ("regular/trello", 1165586, 511),
    ("regular/triangle", 1166097, 510),
    ("regular/triangle-fill", 1166607, 286),
    ("regular/triangle-half", 1166893, 414),
    ("regular/trophy", 1167307, 919),
    ("regular/trophy-fill", 1168226, 607),
    ("regular/tropical-storm", 1168833, 411),
    ("regular/truck", 1169244, 636),
    ("regular/truck-flatbed", 1169880, 514),
    ("regular/truck-front", 1170394, 809),
    ("regular/truck-front-fill", 1171203, 576),
    ("regular/tsunami", 1171779, 1785),
    ("regular/tux", 1173564, 4784),
    ("regular/tv", 1178348, 614),
    ("regular/tv-fill", 1178962, 255),
    ("regular/twitch", 1179217, 334),
    ("regular/twitter", 1179551, 586),
    ("regular/twitter-x", 1180137, 301),
    ("regular/type", 1180438, 619),
    ("regular/type-bold", 1181057, 465),
    ("regular/type-h1", 1181522, 254),
    ("regular/type-h2", 1181776, 460),
    ("regular/type-h3", 1182236, 623),
    ("regular/type-h4", 1182859, 335),
    ("regular/type-h5", 1183194, 516),
    ("regular/type-h6", 1183710, 630),
    ("regular/type-italic", 1184340, 351),
    ("regular/type-strikethrough", 1184691, 574),
    ("regular/type-underline", 1185265, 319),
    ("regular/typescript", 1185584, 780),
    ("regular/ubuntu", 1186364, 740),
    ("regular/ui-checks", 1187104, 748),
    ("regular/ui-checks-grid", 1187852, 725),
    ("regular/ui-radios", 1188577, 532),
    ("regular/ui-radios-grid", 1189109, 487),
    ("regular/umbrella", 1189596, 1614),
    ("regular/umbrella-fill", 1191210, 1171),
    ("regular/unindent", 1192381, 402),
    ("regular/union", 1192783, 249),
    ("regular/unity", 1193032, 583),
    ("regular/universal-access", 1193615, 400),
    ("regular/universal-access-circle", 1194015, 506),
    ("regular/unlock", 1194521, 419),
    ("regular/unlock-fill", 1194940, 327),
    ("regular/unlock2", 1195267, 480),
    ("regular/unlock2-fill", 1195747, 387),
    ("regular/upc", 1196134, 371),
    ("regular/upc-scan", 1196505, 762),
    ("regular/upload", 1197267, 419),
    ("regular/usb", 1197686, 351),
    ("regular/usb-c", 1198037, 288),
    ("regular/usb-c-fill", 1198325, 228),
    ("regular/usb-drive", 1198553, 347),
    ("regular/usb-drive-fill", 1198900, 298),
    ("regular/usb-fill", 1199198, 333),
    ("regular/usb-micro", 1199531, 415),
    ("regular/usb-micro-fill", 1199946, 375),
    ("regular/usb-mini", 1200321, 456),
    ("regular/usb-mini-fill", 1200777, 368),
    ("regular/usb-plug", 1201145, 571),
    ("regular/usb-plug-fill", 1201716, 438),
    ("regular/usb-symbol", 1202154, 660),
    ("regular/valentine", 1202814, 692),
    ("regular/valentine2", 1203506, 681),
    ("regular/vector-pen", 1204187, 524),
    ("regular/view-list", 1204711, 408),
    ("regular/view-stacked", 1205119, 428),
    ("regular/vignette", 1205547, 755),
    ("regular/vimeo", 1206302, 523),
    ("regular/vinyl", 1206825, 338),
    ("regular/vinyl-fill", 1207163, 295),
    ("regular/virus", 1207458, 1015),
    ("regular/virus2", 1208473, 999),
    ("regular/voicemail", 1209472, 307),
    ("regular/volume-down", 1209779, 458),
    ("regular/volume-down-fill", 1210237, 384),
    ("regular/volume-mute", 1210621, 551),
    ("regular/volume-mute-fill", 1211172, 489),
    ("regular/volume-off", 1211661, 357),
    ("regular/volume-off-fill", 1212018, 291),
    ("regular/volume-up", 1212309, 750),
    ("regular/volume-up-fill", 1213059, 693),
    ("regular/vr", 1213752, 364),
    ("regular/wallet", 1214116, 369),
    ("regular/wallet-fill", 1214485, 517),
    ("regular/wallet2", 1215002, 404),
    ("regular/watch", 1215406, 525),
    ("regular/water", 1215931, 1813),
    ("regular/webcam", 1217744, 590),
    ("regular/webcam-fill", 1218334, 576),
    ("regular/wechat", 1218910, 1021),
    ("regular/whatsapp", 1219931, 1189),
    ("regular/wifi", 1221120, 911),
    ("regular/wifi-1", 1222031, 486),
    ("regular/wifi-2", 1222517, 694),
    ("regular/wifi-off", 1223211, 945),
    ("regular/wikipedia", 1224156, 1291),
    ("regular/wind", 1225447, 421),
    ("regular/window", 1225868, 419),
    ("regular/window-dash", 1226287, 537),
    ("regular/window-desktop", 1226824, 532),
    ("regular/window-dock", 1227356, 559),
    ("regular/window-fullscreen", 1227915, 385),
    ("regular/window-plus", 1228300, 583),
    ("regular/window-sidebar", 1228883, 436),
    ("regular/window-split", 1229319, 439),
    ("regular/window-stack", 1229758, 517),
    ("regular/window-x", 1230275, 662),
    ("regular/windows", 1230937, 266),
    ("regular/wordpress", 1231203, 1142),
    ("regular/wrench", 1232345, 521),
    ("regular/wrench-adjustable", 1232866, 630),
    ("regular/wrench-adjustable-circle", 1233496, 645),
    ("regular/wrench-adjustable-circle-fill", 1234141, 649),
    ("regular/x", 1234790, 331),
    ("regular/x-circle", 1235121, 420),
    ("regular/x-circle-fill", 1235541, 351),
    ("regular/x-diamond", 1235892, 619),
    ("regular/x-diamond-fill", 1236511, 463),
    ("regular/x-lg", 1236974, 308),
    ("regular/x-octagon", 1237282, 632),
    ("regular/x-octagon-fill", 1237914, 559),
    ("regular/x-square", 1238473, 491),
    ("regular/x-square-fill", 1238964, 397),
    ("regular/xbox", 1239361, 1252),
    ("regular/yelp", 1240613, 2422),
    ("regular/yin-yang", 1243035, 386),
    ("regular/youtube", 1243421, 893),
    ("regular/zoom-in", 1244314, 531),
    ("regular/zoom-out", 1244845, 484),
];

/// Distinct icon names (sorted; metadata only).
pub const NAMES: &[&str] = &[
    "0-circle",
    "0-circle-fill",
    "0-square",
    "0-square-fill",
    "1-circle",
    "1-circle-fill",
    "1-square",
    "1-square-fill",
    "123",
    "2-circle",
    "2-circle-fill",
    "2-square",
    "2-square-fill",
    "3-circle",
    "3-circle-fill",
    "3-square",
    "3-square-fill",
    "4-circle",
    "4-circle-fill",
    "4-square",
    "4-square-fill",
    "5-circle",
    "5-circle-fill",
    "5-square",
    "5-square-fill",
    "6-circle",
    "6-circle-fill",
    "6-square",
    "6-square-fill",
    "7-circle",
    "7-circle-fill",
    "7-square",
    "7-square-fill",
    "8-circle",
    "8-circle-fill",
    "8-square",
    "8-square-fill",
    "9-circle",
    "9-circle-fill",
    "9-square",
    "9-square-fill",
    "activity",
    "airplane",
    "airplane-engines",
    "airplane-engines-fill",
    "airplane-fill",
    "alarm",
    "alarm-fill",
    "alexa",
    "align-bottom",
    "align-center",
    "align-end",
    "align-middle",
    "align-start",
    "align-top",
    "alipay",
    "alphabet",
    "alphabet-uppercase",
    "alt",
    "amazon",
    "amd",
    "android",
    "android2",
    "anthropic",
    "app",
    "app-indicator",
    "apple",
    "apple-music",
    "archive",
    "archive-fill",
    "arrow-90deg-down",
    "arrow-90deg-left",
    "arrow-90deg-right",
    "arrow-90deg-up",
    "arrow-bar-down",
    "arrow-bar-left",
    "arrow-bar-right",
    "arrow-bar-up",
    "arrow-clockwise",
    "arrow-counterclockwise",
    "arrow-down",
    "arrow-down-circle",
    "arrow-down-circle-fill",
    "arrow-down-left",
    "arrow-down-left-circle",
    "arrow-down-left-circle-fill",
    "arrow-down-left-square",
    "arrow-down-left-square-fill",
    "arrow-down-right",
    "arrow-down-right-circle",
    "arrow-down-right-circle-fill",
    "arrow-down-right-square",
    "arrow-down-right-square-fill",
    "arrow-down-short",
    "arrow-down-square",
    "arrow-down-square-fill",
    "arrow-down-up",
    "arrow-left",
    "arrow-left-circle",
    "arrow-left-circle-fill",
    "arrow-left-right",
    "arrow-left-short",
    "arrow-left-square",
    "arrow-left-square-fill",
    "arrow-repeat",
    "arrow-return-left",
    "arrow-return-right",
    "arrow-right",
    "arrow-right-circle",
    "arrow-right-circle-fill",
    "arrow-right-short",
    "arrow-right-square",
    "arrow-right-square-fill",
    "arrow-through-heart",
    "arrow-through-heart-fill",
    "arrow-up",
    "arrow-up-circle",
    "arrow-up-circle-fill",
    "arrow-up-left",
    "arrow-up-left-circle",
    "arrow-up-left-circle-fill",
    "arrow-up-left-square",
    "arrow-up-left-square-fill",
    "arrow-up-right",
    "arrow-up-right-circle",
    "arrow-up-right-circle-fill",
    "arrow-up-right-square",
    "arrow-up-right-square-fill",
    "arrow-up-short",
    "arrow-up-square",
    "arrow-up-square-fill",
    "arrows",
    "arrows-angle-contract",
    "arrows-angle-expand",
    "arrows-collapse",
    "arrows-collapse-vertical",
    "arrows-expand",
    "arrows-expand-vertical",
    "arrows-fullscreen",
    "arrows-move",
    "arrows-vertical",
    "aspect-ratio",
    "aspect-ratio-fill",
    "asterisk",
    "at",
    "award",
    "award-fill",
    "back",
    "backpack",
    "backpack-fill",
    "backpack2",
    "backpack2-fill",
    "backpack3",
    "backpack3-fill",
    "backpack4",
    "backpack4-fill",
    "backspace",
    "backspace-fill",
    "backspace-reverse",
    "backspace-reverse-fill",
    "badge-3d",
    "badge-3d-fill",
    "badge-4k",
    "badge-4k-fill",
    "badge-8k",
    "badge-8k-fill",
    "badge-ad",
    "badge-ad-fill",
    "badge-ar",
    "badge-ar-fill",
    "badge-cc",
    "badge-cc-fill",
    "badge-hd",
    "badge-hd-fill",
    "badge-sd",
    "badge-sd-fill",
    "badge-tm",
    "badge-tm-fill",
    "badge-vo",
    "badge-vo-fill",
    "badge-vr",
    "badge-vr-fill",
    "badge-wc",
    "badge-wc-fill",
    "bag",
    "bag-check",
    "bag-check-fill",
    "bag-dash",
    "bag-dash-fill",
    "bag-fill",
    "bag-heart",
    "bag-heart-fill",
    "bag-plus",
    "bag-plus-fill",
    "bag-x",
    "bag-x-fill",
    "balloon",
    "balloon-fill",
    "balloon-heart",
    "balloon-heart-fill",
    "ban",
    "ban-fill",
    "bandaid",
    "bandaid-fill",
    "bank",
    "bank2",
    "bar-chart",
    "bar-chart-fill",
    "bar-chart-line",
    "bar-chart-line-fill",
    "bar-chart-steps",
    "basket",
    "basket-fill",
    "basket2",
    "basket2-fill",
    "basket3",
    "basket3-fill",
    "battery",
    "battery-charging",
    "battery-full",
    "battery-half",
    "battery-low",
    "beaker",
    "beaker-fill",
    "behance",
    "bell",
    "bell-fill",
    "bell-slash",
    "bell-slash-fill",
    "bezier",
    "bezier2",
    "bicycle",
    "bing",
    "binoculars",
    "binoculars-fill",
    "blockquote-left",
    "blockquote-right",
    "bluesky",
    "bluetooth",
    "body-text",
    "book",
    "book-fill",
    "book-half",
    "bookmark",
    "bookmark-check",
    "bookmark-check-fill",
    "bookmark-dash",
    "bookmark-dash-fill",
    "bookmark-fill",
    "bookmark-heart",
    "bookmark-heart-fill",
    "bookmark-plus",
    "bookmark-plus-fill",
    "bookmark-star",
    "bookmark-star-fill",
    "bookmark-x",
    "bookmark-x-fill",
    "bookmarks",
    "bookmarks-fill",
    "bookshelf",
    "boombox",
    "boombox-fill",
    "bootstrap",
    "bootstrap-fill",
    "bootstrap-reboot",
    "border",
    "border-all",
    "border-bottom",
    "border-center",
    "border-inner",
    "border-left",
    "border-middle",
    "border-outer",
    "border-right",
    "border-style",
    "border-top",
    "border-width",
    "bounding-box",
    "bounding-box-circles",
    "box",
    "box-arrow-down",
    "box-arrow-down-left",
    "box-arrow-down-right",
    "box-arrow-in-down",
    "box-arrow-in-down-left",
    "box-arrow-in-down-right",
    "box-arrow-in-left",
    "box-arrow-in-right",
    "box-arrow-in-up",
    "box-arrow-in-up-left",
    "box-arrow-in-up-right",
    "box-arrow-left",
    "box-arrow-right",
    "box-arrow-up",
    "box-arrow-up-left",
    "box-arrow-up-right",
    "box-fill",
    "box-seam",
    "box-seam-fill",
    "box2",
    "box2-fill",
    "box2-heart",
    "box2-heart-fill",
    "boxes",
    "braces",
    "braces-asterisk",
    "bricks",
    "briefcase",
    "briefcase-fill",
    "brightness-alt-high",
    "brightness-alt-high-fill",
    "brightness-alt-low",
    "brightness-alt-low-fill",
    "brightness-high",
    "brightness-high-fill",
    "brightness-low",
    "brightness-low-fill",
    "brilliance",
    "broadcast",
    "broadcast-pin",
    "browser-chrome",
    "browser-edge",
    "browser-firefox",
    "browser-safari",
    "brush",
    "brush-fill",
    "bucket",
    "bucket-fill",
    "bug",
    "bug-fill",
    "building",
    "building-add",
    "building-check",
    "building-dash",
    "building-down",
    "building-exclamation",
    "building-fill",
    "building-fill-add",
    "building-fill-check",
    "building-fill-dash",
    "building-fill-down",
    "building-fill-exclamation",
    "building-fill-gear",
    "building-fill-lock",
    "building-fill-slash",
    "building-fill-up",
    "building-fill-x",
    "building-gear",
    "building-lock",
    "building-slash",
    "building-up",
    "building-x",
    "buildings",
    "buildings-fill",
    "bullseye",
    "bus-front",
    "bus-front-fill",
    "c-circle",
    "c-circle-fill",
    "c-square",
    "c-square-fill",
    "cake",
    "cake-fill",
    "cake2",
    "cake2-fill",
    "calculator",
    "calculator-fill",
    "calendar",
    "calendar-check",
    "calendar-check-fill",
    "calendar-date",
    "calendar-date-fill",
    "calendar-day",
    "calendar-day-fill",
    "calendar-event",
    "calendar-event-fill",
    "calendar-fill",
    "calendar-heart",
    "calendar-heart-fill",
    "calendar-minus",
    "calendar-minus-fill",
    "calendar-month",
    "calendar-month-fill",
    "calendar-plus",
    "calendar-plus-fill",
    "calendar-range",
    "calendar-range-fill",
    "calendar-week",
    "calendar-week-fill",
    "calendar-x",
    "calendar-x-fill",
    "calendar2",
    "calendar2-check",
    "calendar2-check-fill",
    "calendar2-date",
    "calendar2-date-fill",
    "calendar2-day",
    "calendar2-day-fill",
    "calendar2-event",
    "calendar2-event-fill",
    "calendar2-fill",
    "calendar2-heart",
    "calendar2-heart-fill",
    "calendar2-minus",
    "calendar2-minus-fill",
    "calendar2-month",
    "calendar2-month-fill",
    "calendar2-plus",
    "calendar2-plus-fill",
    "calendar2-range",
    "calendar2-range-fill",
    "calendar2-week",
    "calendar2-week-fill",
    "calendar2-x",
    "calendar2-x-fill",
    "calendar3",
    "calendar3-event",
    "calendar3-event-fill",
    "calendar3-fill",
    "calendar3-range",
    "calendar3-range-fill",
    "calendar3-week",
    "calendar3-week-fill",
    "calendar4",
    "calendar4-event",
    "calendar4-range",
    "calendar4-week",
    "camera",
    "camera-fill",
    "camera-reels",
    "camera-reels-fill",
    "camera-video",
    "camera-video-fill",
    "camera-video-off",
    "camera-video-off-fill",
    "camera2",
    "capslock",
    "capslock-fill",
    "capsule",
    "capsule-pill",
    "car-front",
    "car-front-fill",
    "card-checklist",
    "card-heading",
    "card-image",
    "card-list",
    "card-text",
    "caret-down",
    "caret-down-fill",
    "caret-down-square",
    "caret-down-square-fill",
    "caret-left",
    "caret-left-fill",
    "caret-left-square",
    "caret-left-square-fill",
    "caret-right",
    "caret-right-fill",
    "caret-right-square",
    "caret-right-square-fill",
    "caret-up",
    "caret-up-fill",
    "caret-up-square",
    "caret-up-square-fill",
    "cart",
    "cart-check",
    "cart-check-fill",
    "cart-dash",
    "cart-dash-fill",
    "cart-fill",
    "cart-plus",
    "cart-plus-fill",
    "cart-x",
    "cart-x-fill",
    "cart2",
    "cart3",
    "cart4",
    "cash",
    "cash-coin",
    "cash-stack",
    "cassette",
    "cassette-fill",
    "cast",
    "cc-circle",
    "cc-circle-fill",
    "cc-square",
    "cc-square-fill",
    "chat",
    "chat-dots",
    "chat-dots-fill",
    "chat-fill",
    "chat-heart",
    "chat-heart-fill",
    "chat-left",
    "chat-left-dots",
    "chat-left-dots-fill",
    "chat-left-fill",
    "chat-left-heart",
    "chat-left-heart-fill",
    "chat-left-quote",
    "chat-left-quote-fill",
    "chat-left-text",
    "chat-left-text-fill",
    "chat-quote",
    "chat-quote-fill",
    "chat-right",
    "chat-right-dots",
    "chat-right-dots-fill",
    "chat-right-fill",
    "chat-right-heart",
    "chat-right-heart-fill",
    "chat-right-quote",
    "chat-right-quote-fill",
    "chat-right-text",
    "chat-right-text-fill",
    "chat-square",
    "chat-square-dots",
    "chat-square-dots-fill",
    "chat-square-fill",
    "chat-square-heart",
    "chat-square-heart-fill",
    "chat-square-quote",
    "chat-square-quote-fill",
    "chat-square-text",
    "chat-square-text-fill",
    "chat-text",
    "chat-text-fill",
    "check",
    "check-all",
    "check-circle",
    "check-circle-fill",
    "check-lg",
    "check-square",
    "check-square-fill",
    "check2",
    "check2-all",
    "check2-circle",
    "check2-square",
    "chevron-bar-contract",
    "chevron-bar-down",
    "chevron-bar-expand",
    "chevron-bar-left",
    "chevron-bar-right",
    "chevron-bar-up",
    "chevron-compact-down",
    "chevron-compact-left",
    "chevron-compact-right",
    "chevron-compact-up",
    "chevron-contract",
    "chevron-double-down",
    "chevron-double-left",
    "chevron-double-right",
    "chevron-double-up",
    "chevron-down",
    "chevron-expand",
    "chevron-left",
    "chevron-right",
    "chevron-up",
    "circle",
    "circle-fill",
    "circle-half",
    "circle-square",
    "claude",
    "clipboard",
    "clipboard-check",
    "clipboard-check-fill",
    "clipboard-data",
    "clipboard-data-fill",
    "clipboard-fill",
    "clipboard-heart",
    "clipboard-heart-fill",
    "clipboard-minus",
    "clipboard-minus-fill",
    "clipboard-plus",
    "clipboard-plus-fill",
    "clipboard-pulse",
    "clipboard-x",
    "clipboard-x-fill",
    "clipboard2",
    "clipboard2-check",
    "clipboard2-check-fill",
    "clipboard2-data",
    "clipboard2-data-fill",
    "clipboard2-fill",
    "clipboard2-heart",
    "clipboard2-heart-fill",
    "clipboard2-minus",
    "clipboard2-minus-fill",
    "clipboard2-plus",
    "clipboard2-plus-fill",
    "clipboard2-pulse",
    "clipboard2-pulse-fill",
    "clipboard2-x",
    "clipboard2-x-fill",
    "clock",
    "clock-fill",
    "clock-history",
    "cloud",
    "cloud-arrow-down",
    "cloud-arrow-down-fill",
    "cloud-arrow-up",
    "cloud-arrow-up-fill",
    "cloud-check",
    "cloud-check-fill",
    "cloud-download",
    "cloud-download-fill",
    "cloud-drizzle",
    "cloud-drizzle-fill",
    "cloud-fill",
    "cloud-fog",
    "cloud-fog-fill",
    "cloud-fog2",
    "cloud-fog2-fill",
    "cloud-hail",
    "cloud-hail-fill",
    "cloud-haze",
    "cloud-haze-fill",
    "cloud-haze2",
    "cloud-haze2-fill",
    "cloud-lightning",
    "cloud-lightning-fill",
    "cloud-lightning-rain",
    "cloud-lightning-rain-fill",
    "cloud-minus",
    "cloud-minus-fill",
    "cloud-moon",
    "cloud-moon-fill",
    "cloud-plus",
    "cloud-plus-fill",
    "cloud-rain",
    "cloud-rain-fill",
    "cloud-rain-heavy",
    "cloud-rain-heavy-fill",
    "cloud-slash",
    "cloud-slash-fill",
    "cloud-sleet",
    "cloud-sleet-fill",
    "cloud-snow",
    "cloud-snow-fill",
    "cloud-sun",
    "cloud-sun-fill",
    "cloud-upload",
    "cloud-upload-fill",
    "clouds",
    "clouds-fill",
    "cloudy",
    "cloudy-fill",
    "code",
    "code-slash",
    "code-square",
    "coin",
    "collection",
    "collection-fill",
    "collection-play",
    "collection-play-fill",
    "columns",
    "columns-gap",
    "command",
    "compass",
    "compass-fill",
    "cone",
    "cone-striped",
    "controller",
    "cookie",
    "copy",
    "cpu",
    "cpu-fill",
    "credit-card",
    "credit-card-2-back",
    "credit-card-2-back-fill",
    "credit-card-2-front",
    "credit-card-2-front-fill",
    "credit-card-fill",
    "crop",
    "crosshair",
    "crosshair2",
    "css",
    "cup",
    "cup-fill",
    "cup-hot",
    "cup-hot-fill",
    "cup-straw",
    "currency-bitcoin",
    "currency-dollar",
    "currency-euro",
    "currency-exchange",
    "currency-pound",
    "currency-rupee",
    "currency-yen",
    "cursor",
    "cursor-fill",
    "cursor-text",
    "dash",
    "dash-circle",
    "dash-circle-dotted",
    "dash-circle-fill",
    "dash-lg",
    "dash-square",
    "dash-square-dotted",
    "dash-square-fill",
    "database",
    "database-add",
    "database-check",
    "database-dash",
    "database-down",
    "database-exclamation",
    "database-fill",
    "database-fill-add",
    "database-fill-check",
    "database-fill-dash",
    "database-fill-down",
    "database-fill-exclamation",
    "database-fill-gear",
    "database-fill-lock",
    "database-fill-slash",
    "database-fill-up",
    "database-fill-x",
    "database-gear",
    "database-lock",
    "database-slash",
    "database-up",
    "database-x",
    "device-hdd",
    "device-hdd-fill",
    "device-ssd",
    "device-ssd-fill",
    "diagram-2",
    "diagram-2-fill",
    "diagram-3",
    "diagram-3-fill",
    "diamond",
    "diamond-fill",
    "diamond-half",
    "dice-1",
    "dice-1-fill",
    "dice-2",
    "dice-2-fill",
    "dice-3",
    "dice-3-fill",
    "dice-4",
    "dice-4-fill",
    "dice-5",
    "dice-5-fill",
    "dice-6",
    "dice-6-fill",
    "disc",
    "disc-fill",
    "discord",
    "display",
    "display-fill",
    "displayport",
    "displayport-fill",
    "distribute-horizontal",
    "distribute-vertical",
    "door-closed",
    "door-closed-fill",
    "door-open",
    "door-open-fill",
    "dot",
    "download",
    "dpad",
    "dpad-fill",
    "dribbble",
    "dropbox",
    "droplet",
    "droplet-fill",
    "droplet-half",
    "duffle",
    "duffle-fill",
    "ear",
    "ear-fill",
    "earbuds",
    "easel",
    "easel-fill",
    "easel2",
    "easel2-fill",
    "easel3",
    "easel3-fill",
    "egg",
    "egg-fill",
    "egg-fried",
    "eject",
    "eject-fill",
    "emoji-angry",
    "emoji-angry-fill",
    "emoji-astonished",
    "emoji-astonished-fill",
    "emoji-dizzy",
    "emoji-dizzy-fill",
    "emoji-expressionless",
    "emoji-expressionless-fill",
    "emoji-frown",
    "emoji-frown-fill",
    "emoji-grimace",
    "emoji-grimace-fill",
    "emoji-grin",
    "emoji-grin-fill",
    "emoji-heart-eyes",
    "emoji-heart-eyes-fill",
    "emoji-kiss",
    "emoji-kiss-fill",
    "emoji-laughing",
    "emoji-laughing-fill",
    "emoji-neutral",
    "emoji-neutral-fill",
    "emoji-smile",
    "emoji-smile-fill",
    "emoji-smile-upside-down",
    "emoji-smile-upside-down-fill",
    "emoji-sunglasses",
    "emoji-sunglasses-fill",
    "emoji-surprise",
    "emoji-surprise-fill",
    "emoji-tear",
    "emoji-tear-fill",
    "emoji-wink",
    "emoji-wink-fill",
    "envelope",
    "envelope-arrow-down",
    "envelope-arrow-down-fill",
    "envelope-arrow-up",
    "envelope-arrow-up-fill",
    "envelope-at",
    "envelope-at-fill",
    "envelope-check",
    "envelope-check-fill",
    "envelope-dash",
    "envelope-dash-fill",
    "envelope-exclamation",
    "envelope-exclamation-fill",
    "envelope-fill",
    "envelope-heart",
    "envelope-heart-fill",
    "envelope-open",
    "envelope-open-fill",
    "envelope-open-heart",
    "envelope-open-heart-fill",
    "envelope-paper",
    "envelope-paper-fill",
    "envelope-paper-heart",
    "envelope-paper-heart-fill",
    "envelope-plus",
    "envelope-plus-fill",
    "envelope-slash",
    "envelope-slash-fill",
    "envelope-x",
    "envelope-x-fill",
    "eraser",
    "eraser-fill",
    "escape",
    "ethernet",
    "ev-front",
    "ev-front-fill",
    "ev-station",
    "ev-station-fill",
    "exclamation",
    "exclamation-circle",
    "exclamation-circle-fill",
    "exclamation-diamond",
    "exclamation-diamond-fill",
    "exclamation-lg",
    "exclamation-octagon",
    "exclamation-octagon-fill",
    "exclamation-square",
    "exclamation-square-fill",
    "exclamation-triangle",
    "exclamation-triangle-fill",
    "exclude",
    "explicit",
    "explicit-fill",
    "exposure",
    "eye",
    "eye-fill",
    "eye-slash",
    "eye-slash-fill",
    "eyedropper",
    "eyeglasses",
    "facebook",
    "fan",
    "fast-forward",
    "fast-forward-btn",
    "fast-forward-btn-fill",
    "fast-forward-circle",
    "fast-forward-circle-fill",
    "fast-forward-fill",
    "feather",
    "feather2",
    "file",
    "file-arrow-down",
    "file-arrow-down-fill",
    "file-arrow-up",
    "file-arrow-up-fill",
    "file-bar-graph",
    "file-bar-graph-fill",
    "file-binary",
    "file-binary-fill",
    "file-break",
    "file-break-fill",
    "file-check",
    "file-check-fill",
    "file-code",
    "file-code-fill",
    "file-diff",
    "file-diff-fill",
    "file-earmark",
    "file-earmark-arrow-down",
    "file-earmark-arrow-down-fill",
    "file-earmark-arrow-up",
    "file-earmark-arrow-up-fill",
    "file-earmark-bar-graph",
    "file-earmark-bar-graph-fill",
    "file-earmark-binary",
    "file-earmark-binary-fill",
    "file-earmark-break",
    "file-earmark-break-fill",
    "file-earmark-check",
    "file-earmark-check-fill",
    "file-earmark-code",
    "file-earmark-code-fill",
    "file-earmark-diff",
    "file-earmark-diff-fill",
    "file-earmark-easel",
    "file-earmark-easel-fill",
    "file-earmark-excel",
    "file-earmark-excel-fill",
    "file-earmark-fill",
    "file-earmark-font",
    "file-earmark-font-fill",
    "file-earmark-image",
    "file-earmark-image-fill",
    "file-earmark-lock",
    "file-earmark-lock-fill",
    "file-earmark-lock2",
    "file-earmark-lock2-fill",
    "file-earmark-medical",
    "file-earmark-medical-fill",
    "file-earmark-minus",
    "file-earmark-minus-fill",
    "file-earmark-music",
    "file-earmark-music-fill",
    "file-earmark-pdf",
    "file-earmark-pdf-fill",
    "file-earmark-person",
    "file-earmark-person-fill",
    "file-earmark-play",
    "file-earmark-play-fill",
    "file-earmark-plus",
    "file-earmark-plus-fill",
    "file-earmark-post",
    "file-earmark-post-fill",
    "file-earmark-ppt",
    "file-earmark-ppt-fill",
    "file-earmark-richtext",
    "file-earmark-richtext-fill",
    "file-earmark-ruled",
    "file-earmark-ruled-fill",
    "file-earmark-slides",
    "file-earmark-slides-fill",
    "file-earmark-spreadsheet",
    "file-earmark-spreadsheet-fill",
    "file-earmark-text",
    "file-earmark-text-fill",
    "file-earmark-word",
    "file-earmark-word-fill",
    "file-earmark-x",
    "file-earmark-x-fill",
    "file-earmark-zip",
    "file-earmark-zip-fill",
    "file-easel",
    "file-easel-fill",
    "file-excel",
    "file-excel-fill",
    "file-fill",
    "file-font",
    "file-font-fill",
    "file-image",
    "file-image-fill",
    "file-lock",
    "file-lock-fill",
    "file-lock2",
    "file-lock2-fill",
    "file-medical",
    "file-medical-fill",
    "file-minus",
    "file-minus-fill",
    "file-music",
    "file-music-fill",
    "file-pdf",
    "file-pdf-fill",
    "file-person",
    "file-person-fill",
    "file-play",
    "file-play-fill",
    "file-plus",
    "file-plus-fill",
    "file-post",
    "file-post-fill",
    "file-ppt",
    "file-ppt-fill",
    "file-richtext",
    "file-richtext-fill",
    "file-ruled",
    "file-ruled-fill",
    "file-slides",
    "file-slides-fill",
    "file-spreadsheet",
    "file-spreadsheet-fill",
    "file-text",
    "file-text-fill",
    "file-word",
    "file-word-fill",
    "file-x",
    "file-x-fill",
    "file-zip",
    "file-zip-fill",
    "files",
    "files-alt",
    "filetype-aac",
    "filetype-ai",
    "filetype-bmp",
    "filetype-cs",
    "filetype-css",
    "filetype-csv",
    "filetype-doc",
    "filetype-docx",
    "filetype-exe",
    "filetype-gif",
    "filetype-heic",
    "filetype-html",
    "filetype-java",
    "filetype-jpg",
    "filetype-js",
    "filetype-json",
    "filetype-jsx",
    "filetype-key",
    "filetype-m4p",
    "filetype-md",
    "filetype-mdx",
    "filetype-mov",
    "filetype-mp3",
    "filetype-mp4",
    "filetype-otf",
    "filetype-pdf",
    "filetype-php",
    "filetype-png",
    "filetype-ppt",
    "filetype-pptx",
    "filetype-psd",
    "filetype-py",
    "filetype-raw",
    "filetype-rb",
    "filetype-sass",
    "filetype-scss",
    "filetype-sh",
    "filetype-sql",
    "filetype-svg",
    "filetype-tiff",
    "filetype-tsx",
    "filetype-ttf",
    "filetype-txt",
    "filetype-wav",
    "filetype-woff",
    "filetype-xls",
    "filetype-xlsx",
    "filetype-xml",
    "filetype-yml",
    "film",
    "filter",
    "filter-circle",
    "filter-circle-fill",
    "filter-left",
    "filter-right",
    "filter-square",
    "filter-square-fill",
    "fingerprint",
    "fire",
    "flag",
    "flag-fill",
    "flask",
    "flask-fill",
    "flask-florence",
    "flask-florence-fill",
    "floppy",
    "floppy-fill",
    "floppy2",
    "floppy2-fill",
    "flower1",
    "flower2",
    "flower3",
    "folder",
    "folder-check",
    "folder-fill",
    "folder-minus",
    "folder-plus",
    "folder-symlink",
    "folder-symlink-fill",
    "folder-x",
    "folder2",
    "folder2-open",
    "fonts",
    "fork-knife",
    "forward",
    "forward-fill",
    "front",
    "fuel-pump",
    "fuel-pump-diesel",
    "fuel-pump-diesel-fill",
    "fuel-pump-fill",
    "fullscreen",
    "fullscreen-exit",
    "funnel",
    "funnel-fill",
    "gear",
    "gear-fill",
    "gear-wide",
    "gear-wide-connected",
    "gem",
    "gender-ambiguous",
    "gender-female",
    "gender-male",
    "gender-neuter",
    "gender-trans",
    "geo",
    "geo-alt",
    "geo-alt-fill",
    "geo-fill",
    "gift",
    "gift-fill",
    "git",
    "github",
    "gitlab",
    "globe",
    "globe-americas",
    "globe-americas-fill",
    "globe-asia-australia",
    "globe-asia-australia-fill",
    "globe-central-south-asia",
    "globe-central-south-asia-fill",
    "globe-europe-africa",
    "globe-europe-africa-fill",
    "globe2",
    "google",
    "google-play",
    "gpu-card",
    "graph-down",
    "graph-down-arrow",
    "graph-up",
    "graph-up-arrow",
    "grid",
    "grid-1x2",
    "grid-1x2-fill",
    "grid-3x2",
    "grid-3x2-gap",
    "grid-3x2-gap-fill",
    "grid-3x3",
    "grid-3x3-gap",
    "grid-3x3-gap-fill",
    "grid-fill",
    "grip-horizontal",
    "grip-vertical",
    "h-circle",
    "h-circle-fill",
    "h-square",
    "h-square-fill",
    "hammer",
    "hand-index",
    "hand-index-fill",
    "hand-index-thumb",
    "hand-index-thumb-fill",
    "hand-thumbs-down",
    "hand-thumbs-down-fill",
    "hand-thumbs-up",
    "hand-thumbs-up-fill",
    "handbag",
    "handbag-fill",
    "hash",
    "hdd",
    "hdd-fill",
    "hdd-network",
    "hdd-network-fill",
    "hdd-rack",
    "hdd-rack-fill",
    "hdd-stack",
    "hdd-stack-fill",
    "hdmi",
    "hdmi-fill",
    "headphones",
    "headset",
    "headset-vr",
    "heart",
    "heart-arrow",
    "heart-fill",
    "heart-half",
    "heart-pulse",
    "heart-pulse-fill",
    "heartbreak",
    "heartbreak-fill",
    "hearts",
    "heptagon",
    "heptagon-fill",
    "heptagon-half",
    "hexagon",
    "hexagon-fill",
    "hexagon-half",
    "highlighter",
    "highlights",
    "hospital",
    "hospital-fill",
    "hourglass",
    "hourglass-bottom",
    "hourglass-split",
    "hourglass-top",
    "house",
    "house-add",
    "house-add-fill",
    "house-check",
    "house-check-fill",
    "house-dash",
    "house-dash-fill",
    "house-door",
    "house-door-fill",
    "house-down",
    "house-down-fill",
    "house-exclamation",
    "house-exclamation-fill",
    "house-fill",
    "house-gear",
    "house-gear-fill",
    "house-heart",
    "house-heart-fill",
    "house-lock",
    "house-lock-fill",
    "house-slash",
    "house-slash-fill",
    "house-up",
    "house-up-fill",
    "house-x",
    "house-x-fill",
    "houses",
    "houses-fill",
    "hr",
    "hurricane",
    "hypnotize",
    "image",
    "image-alt",
    "image-fill",
    "images",
    "inbox",
    "inbox-fill",
    "inboxes",
    "inboxes-fill",
    "incognito",
    "indent",
    "infinity",
    "info",
    "info-circle",
    "info-circle-fill",
    "info-lg",
    "info-square",
    "info-square-fill",
    "input-cursor",
    "input-cursor-text",
    "instagram",
    "intersect",
    "javascript",
    "journal",
    "journal-album",
    "journal-arrow-down",
    "journal-arrow-up",
    "journal-bookmark",
    "journal-bookmark-fill",
    "journal-check",
    "journal-code",
    "journal-medical",
    "journal-minus",
    "journal-plus",
    "journal-richtext",
    "journal-text",
    "journal-x",
    "journals",
    "joystick",
    "justify",
    "justify-left",
    "justify-right",
    "kanban",
    "kanban-fill",
    "key",
    "key-fill",
    "keyboard",
    "keyboard-fill",
    "ladder",
    "lamp",
    "lamp-fill",
    "laptop",
    "laptop-fill",
    "layer-backward",
    "layer-forward",
    "layers",
    "layers-fill",
    "layers-half",
    "layout-sidebar",
    "layout-sidebar-inset",
    "layout-sidebar-inset-reverse",
    "layout-sidebar-reverse",
    "layout-split",
    "layout-text-sidebar",
    "layout-text-sidebar-reverse",
    "layout-text-window",
    "layout-text-window-reverse",
    "layout-three-columns",
    "layout-wtf",
    "leaf",
    "leaf-fill",
    "life-preserver",
    "lightbulb",
    "lightbulb-fill",
    "lightbulb-off",
    "lightbulb-off-fill",
    "lightning",
    "lightning-charge",
    "lightning-charge-fill",
    "lightning-fill",
    "line",
    "link",
    "link-45deg",
    "linkedin",
    "list",
    "list-check",
    "list-columns",
    "list-columns-reverse",
    "list-nested",
    "list-ol",
    "list-stars",
    "list-task",
    "list-ul",
    "lock",
    "lock-fill",
    "luggage",
    "luggage-fill",
    "lungs",
    "lungs-fill",
    "magic",
    "magnet",
    "magnet-fill",
    "mailbox",
    "mailbox-flag",
    "mailbox2",
    "mailbox2-flag",
    "map",
    "map-fill",
    "markdown",
    "markdown-fill",
    "marker-tip",
    "mask",
    "mastodon",
    "measuring-cup",
    "measuring-cup-fill",
    "medium",
    "megaphone",
    "megaphone-fill",
    "memory",
    "menu-app",
    "menu-app-fill",
    "menu-button",
    "menu-button-fill",
    "menu-button-wide",
    "menu-button-wide-fill",
    "menu-down",
    "menu-up",
    "messenger",
    "meta",
    "mic",
    "mic-fill",
    "mic-mute",
    "mic-mute-fill",
    "microsoft",
    "microsoft-teams",
    "minecart",
    "minecart-loaded",
    "modem",
    "modem-fill",
    "moisture",
    "moon",
    "moon-fill",
    "moon-stars",
    "moon-stars-fill",
    "mortarboard",
    "mortarboard-fill",
    "motherboard",
    "motherboard-fill",
    "mouse",
    "mouse-fill",
    "mouse2",
    "mouse2-fill",
    "mouse3",
    "mouse3-fill",
    "music-note",
    "music-note-beamed",
    "music-note-list",
    "music-player",
    "music-player-fill",
    "newspaper",
    "nintendo-switch",
    "node-minus",
    "node-minus-fill",
    "node-plus",
    "node-plus-fill",
    "noise-reduction",
    "nut",
    "nut-fill",
    "nvidia",
    "nvme",
    "nvme-fill",
    "octagon",
    "octagon-fill",
    "octagon-half",
    "openai",
    "opencollective",
    "optical-audio",
    "optical-audio-fill",
    "option",
    "outlet",
    "p-circle",
    "p-circle-fill",
    "p-square",
    "p-square-fill",
    "paint-bucket",
    "palette",
    "palette-fill",
    "palette2",
    "paperclip",
    "paragraph",
    "pass",
    "pass-fill",
    "passport",
    "passport-fill",
    "patch-check",
    "patch-check-fill",
    "patch-exclamation",
    "patch-exclamation-fill",
    "patch-minus",
    "patch-minus-fill",
    "patch-plus",
    "patch-plus-fill",
    "patch-question",
    "patch-question-fill",
    "pause",
    "pause-btn",
    "pause-btn-fill",
    "pause-circle",
    "pause-circle-fill",
    "pause-fill",
    "paypal",
    "pc",
    "pc-display",
    "pc-display-horizontal",
    "pc-horizontal",
    "pci-card",
    "pci-card-network",
    "pci-card-sound",
    "peace",
    "peace-fill",
    "pen",
    "pen-fill",
    "pencil",
    "pencil-fill",
    "pencil-square",
    "pentagon",
    "pentagon-fill",
    "pentagon-half",
    "people",
    "people-fill",
    "percent",
    "perplexity",
    "person",
    "person-add",
    "person-arms-up",
    "person-badge",
    "person-badge-fill",
    "person-bounding-box",
    "person-check",
    "person-check-fill",
    "person-circle",
    "person-dash",
    "person-dash-fill",
    "person-down",
    "person-exclamation",
    "person-fill",
    "person-fill-add",
    "person-fill-check",
    "person-fill-dash",
    "person-fill-down",
    "person-fill-exclamation",
    "person-fill-gear",
    "person-fill-lock",
    "person-fill-slash",
    "person-fill-up",
    "person-fill-x",
    "person-gear",
    "person-heart",
    "person-hearts",
    "person-lines-fill",
    "person-lock",
    "person-plus",
    "person-plus-fill",
    "person-raised-hand",
    "person-rolodex",
    "person-slash",
    "person-square",
    "person-standing",
    "person-standing-dress",
    "person-up",
    "person-vcard",
    "person-vcard-fill",
    "person-video",
    "person-video2",
    "person-video3",
    "person-walking",
    "person-wheelchair",
    "person-workspace",
    "person-x",
    "person-x-fill",
    "phone",
    "phone-fill",
    "phone-flip",
    "phone-landscape",
    "phone-landscape-fill",
    "phone-vibrate",
    "phone-vibrate-fill",
    "pie-chart",
    "pie-chart-fill",
    "piggy-bank",
    "piggy-bank-fill",
    "pin",
    "pin-angle",
    "pin-angle-fill",
    "pin-fill",
    "pin-map",
    "pin-map-fill",
    "pinterest",
    "pip",
    "pip-fill",
    "play",
    "play-btn",
    "play-btn-fill",
    "play-circle",
    "play-circle-fill",
    "play-fill",
    "playstation",
    "plug",
    "plug-fill",
    "plugin",
    "plus",
    "plus-circle",
    "plus-circle-dotted",
    "plus-circle-fill",
    "plus-lg",
    "plus-slash-minus",
    "plus-square",
    "plus-square-dotted",
    "plus-square-fill",
    "postage",
    "postage-fill",
    "postage-heart",
    "postage-heart-fill",
    "postcard",
    "postcard-fill",
    "postcard-heart",
    "postcard-heart-fill",
    "power",
    "prescription",
    "prescription2",
    "printer",
    "printer-fill",
    "projector",
    "projector-fill",
    "puzzle",
    "puzzle-fill",
    "qr-code",
    "qr-code-scan",
    "question",
    "question-circle",
    "question-circle-fill",
    "question-diamond",
    "question-diamond-fill",
    "question-lg",
    "question-octagon",
    "question-octagon-fill",
    "question-square",
    "question-square-fill",
    "quora",
    "quote",
    "r-circle",
    "r-circle-fill",
    "r-square",
    "r-square-fill",
    "radar",
    "radioactive",
    "rainbow",
    "receipt",
    "receipt-cutoff",
    "reception-0",
    "reception-1",
    "reception-2",
    "reception-3",
    "reception-4",
    "record",
    "record-btn",
    "record-btn-fill",
    "record-circle",
    "record-circle-fill",
    "record-fill",
    "record2",
    "record2-fill",
    "recycle",
    "reddit",
    "regex",
    "repeat",
    "repeat-1",
    "reply",
    "reply-all",
    "reply-all-fill",
    "reply-fill",
    "rewind",
    "rewind-btn",
    "rewind-btn-fill",
    "rewind-circle",
    "rewind-circle-fill",
    "rewind-fill",
    "robot",
    "rocket",
    "rocket-fill",
    "rocket-takeoff",
    "rocket-takeoff-fill",
    "router",
    "router-fill",
    "rss",
    "rss-fill",
    "rulers",
    "safe",
    "safe-fill",
    "safe2",
    "safe2-fill",
    "save",
    "save-fill",
    "save2",
    "save2-fill",
    "scissors",
    "scooter",
    "screwdriver",
    "sd-card",
    "sd-card-fill",
    "search",
    "search-heart",
    "search-heart-fill",
    "segmented-nav",
    "send",
    "send-arrow-down",
    "send-arrow-down-fill",
    "send-arrow-up",
    "send-arrow-up-fill",
    "send-check",
    "send-check-fill",
    "send-dash",
    "send-dash-fill",
    "send-exclamation",
    "send-exclamation-fill",
    "send-fill",
    "send-plus",
    "send-plus-fill",
    "send-slash",
    "send-slash-fill",
    "send-x",
    "send-x-fill",
    "server",
    "shadows",
    "share",
    "share-fill",
    "shield",
    "shield-check",
    "shield-exclamation",
    "shield-fill",
    "shield-fill-check",
    "shield-fill-exclamation",
    "shield-fill-minus",
    "shield-fill-plus",
    "shield-fill-x",
    "shield-lock",
    "shield-lock-fill",
    "shield-minus",
    "shield-plus",
    "shield-shaded",
    "shield-slash",
    "shield-slash-fill",
    "shield-x",
    "shift",
    "shift-fill",
    "shop",
    "shop-window",
    "shuffle",
    "sign-dead-end",
    "sign-dead-end-fill",
    "sign-do-not-enter",
    "sign-do-not-enter-fill",
    "sign-intersection",
    "sign-intersection-fill",
    "sign-intersection-side",
    "sign-intersection-side-fill",
    "sign-intersection-t",
    "sign-intersection-t-fill",
    "sign-intersection-y",
    "sign-intersection-y-fill",
    "sign-merge-left",
    "sign-merge-left-fill",
    "sign-merge-right",
    "sign-merge-right-fill",
    "sign-no-left-turn",
    "sign-no-left-turn-fill",
    "sign-no-parking",
    "sign-no-parking-fill",
    "sign-no-right-turn",
    "sign-no-right-turn-fill",
    "sign-railroad",
    "sign-railroad-fill",
    "sign-stop",
    "sign-stop-fill",
    "sign-stop-lights",
    "sign-stop-lights-fill",
    "sign-turn-left",
    "sign-turn-left-fill",
    "sign-turn-right",
    "sign-turn-right-fill",
    "sign-turn-slight-left",
    "sign-turn-slight-left-fill",
    "sign-turn-slight-right",
    "sign-turn-slight-right-fill",
    "sign-yield",
    "sign-yield-fill",
    "signal",
    "signpost",
    "signpost-2",
    "signpost-2-fill",
    "signpost-fill",
    "signpost-split",
    "signpost-split-fill",
    "sim",
    "sim-fill",
    "sim-slash",
    "sim-slash-fill",
    "sina-weibo",
    "skip-backward",
    "skip-backward-btn",
    "skip-backward-btn-fill",
    "skip-backward-circle",
    "skip-backward-circle-fill",
    "skip-backward-fill",
    "skip-end",
    "skip-end-btn",
    "skip-end-btn-fill",
    "skip-end-circle",
    "skip-end-circle-fill",
    "skip-end-fill",
    "skip-forward",
    "skip-forward-btn",
    "skip-forward-btn-fill",
    "skip-forward-circle",
    "skip-forward-circle-fill",
    "skip-forward-fill",
    "skip-start",
    "skip-start-btn",
    "skip-start-btn-fill",
    "skip-start-circle",
    "skip-start-circle-fill",
    "skip-start-fill",
    "skype",
    "slack",
    "slash",
    "slash-circle",
    "slash-circle-fill",
    "slash-lg",
    "slash-square",
    "slash-square-fill",
    "sliders",
    "sliders2",
    "sliders2-vertical",
    "smartwatch",
    "snapchat",
    "snow",
    "snow2",
    "snow3",
    "sort-alpha-down",
    "sort-alpha-down-alt",
    "sort-alpha-up",
    "sort-alpha-up-alt",
    "sort-down",
    "sort-down-alt",
    "sort-numeric-down",
    "sort-numeric-down-alt",
    "sort-numeric-up",
    "sort-numeric-up-alt",
    "sort-up",
    "sort-up-alt",
    "soundwave",
    "sourceforge",
    "speaker",
    "speaker-fill",
    "speedometer",
    "speedometer2",
    "spellcheck",
    "spotify",
    "square",
    "square-fill",
    "square-half",
    "stack",
    "stack-overflow",
    "star",
    "star-fill",
    "star-half",
    "stars",
    "steam",
    "stickies",
    "stickies-fill",
    "sticky",
    "sticky-fill",
    "stop",
    "stop-btn",
    "stop-btn-fill",
    "stop-circle",
    "stop-circle-fill",
    "stop-fill",
    "stoplights",
    "stoplights-fill",
    "stopwatch",
    "stopwatch-fill",
    "strava",
    "stripe",
    "subscript",
    "substack",
    "subtract",
    "suit-club",
    "suit-club-fill",
    "suit-diamond",
    "suit-diamond-fill",
    "suit-heart",
    "suit-heart-fill",
    "suit-spade",
    "suit-spade-fill",
    "suitcase",
    "suitcase-fill",
    "suitcase-lg",
    "suitcase-lg-fill",
    "suitcase2",
    "suitcase2-fill",
    "sun",
    "sun-fill",
    "sunglasses",
    "sunrise",
    "sunrise-fill",
    "sunset",
    "sunset-fill",
    "superscript",
    "symmetry-horizontal",
    "symmetry-vertical",
    "table",
    "tablet",
    "tablet-fill",
    "tablet-landscape",
    "tablet-landscape-fill",
    "tag",
    "tag-fill",
    "tags",
    "tags-fill",
    "taxi-front",
    "taxi-front-fill",
    "telegram",
    "telephone",
    "telephone-fill",
    "telephone-forward",
    "telephone-forward-fill",
    "telephone-inbound",
    "telephone-inbound-fill",
    "telephone-minus",
    "telephone-minus-fill",
    "telephone-outbound",
    "telephone-outbound-fill",
    "telephone-plus",
    "telephone-plus-fill",
    "telephone-x",
    "telephone-x-fill",
    "tencent-qq",
    "terminal",
    "terminal-dash",
    "terminal-fill",
    "terminal-plus",
    "terminal-split",
    "terminal-x",
    "text-center",
    "text-indent-left",
    "text-indent-right",
    "text-left",
    "text-paragraph",
    "text-right",
    "text-wrap",
    "textarea",
    "textarea-resize",
    "textarea-t",
    "thermometer",
    "thermometer-half",
    "thermometer-high",
    "thermometer-low",
    "thermometer-snow",
    "thermometer-sun",
    "threads",
    "threads-fill",
    "three-dots",
    "three-dots-vertical",
    "thunderbolt",
    "thunderbolt-fill",
    "ticket",
    "ticket-detailed",
    "ticket-detailed-fill",
    "ticket-fill",
    "ticket-perforated",
    "ticket-perforated-fill",
    "tiktok",
    "toggle-off",
    "toggle-on",
    "toggle2-off",
    "toggle2-on",
    "toggles",
    "toggles2",
    "tools",
    "tornado",
    "train-freight-front",
    "train-freight-front-fill",
    "train-front",
    "train-front-fill",
    "train-lightrail-front",
    "train-lightrail-front-fill",
    "translate",
    "transparency",
    "trash",
    "trash-fill",
    "trash2",
    "trash2-fill",
    "trash3",
    "trash3-fill",
    "tree",
    "tree-fill",
    "trello",
    "triangle",
    "triangle-fill",
    "triangle-half",
    "trophy",
    "trophy-fill",
    "tropical-storm",
    "truck",
    "truck-flatbed",
    "truck-front",
    "truck-front-fill",
    "tsunami",
    "tux",
    "tv",
    "tv-fill",
    "twitch",
    "twitter",
    "twitter-x",
    "type",
    "type-bold",
    "type-h1",
    "type-h2",
    "type-h3",
    "type-h4",
    "type-h5",
    "type-h6",
    "type-italic",
    "type-strikethrough",
    "type-underline",
    "typescript",
    "ubuntu",
    "ui-checks",
    "ui-checks-grid",
    "ui-radios",
    "ui-radios-grid",
    "umbrella",
    "umbrella-fill",
    "unindent",
    "union",
    "unity",
    "universal-access",
    "universal-access-circle",
    "unlock",
    "unlock-fill",
    "unlock2",
    "unlock2-fill",
    "upc",
    "upc-scan",
    "upload",
    "usb",
    "usb-c",
    "usb-c-fill",
    "usb-drive",
    "usb-drive-fill",
    "usb-fill",
    "usb-micro",
    "usb-micro-fill",
    "usb-mini",
    "usb-mini-fill",
    "usb-plug",
    "usb-plug-fill",
    "usb-symbol",
    "valentine",
    "valentine2",
    "vector-pen",
    "view-list",
    "view-stacked",
    "vignette",
    "vimeo",
    "vinyl",
    "vinyl-fill",
    "virus",
    "virus2",
    "voicemail",
    "volume-down",
    "volume-down-fill",
    "volume-mute",
    "volume-mute-fill",
    "volume-off",
    "volume-off-fill",
    "volume-up",
    "volume-up-fill",
    "vr",
    "wallet",
    "wallet-fill",
    "wallet2",
    "watch",
    "water",
    "webcam",
    "webcam-fill",
    "wechat",
    "whatsapp",
    "wifi",
    "wifi-1",
    "wifi-2",
    "wifi-off",
    "wikipedia",
    "wind",
    "window",
    "window-dash",
    "window-desktop",
    "window-dock",
    "window-fullscreen",
    "window-plus",
    "window-sidebar",
    "window-split",
    "window-stack",
    "window-x",
    "windows",
    "wordpress",
    "wrench",
    "wrench-adjustable",
    "wrench-adjustable-circle",
    "wrench-adjustable-circle-fill",
    "x",
    "x-circle",
    "x-circle-fill",
    "x-diamond",
    "x-diamond-fill",
    "x-lg",
    "x-octagon",
    "x-octagon-fill",
    "x-square",
    "x-square-fill",
    "xbox",
    "yelp",
    "yin-yang",
    "youtube",
    "zoom-in",
    "zoom-out",
];

pub const META: super::IconPackMeta = super::IconPackMeta {
    pack: super::IconPack::Bootstrap,
    upstream: "https://github.com/twbs/icons",
    license_id: "MIT",
    icon_count: 2078,
    styles: &["regular"],
};

pub const Icon0Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "0-circle", "regular");
pub const Icon0CircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "0-circle-fill", "regular");
pub const Icon0Square: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "0-square", "regular");
pub const Icon0SquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "0-square-fill", "regular");
pub const Icon1Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "1-circle", "regular");
pub const Icon1CircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "1-circle-fill", "regular");
pub const Icon1Square: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "1-square", "regular");
pub const Icon1SquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "1-square-fill", "regular");
pub const Icon123: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "123", "regular");
pub const Icon2Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "2-circle", "regular");
pub const Icon2CircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "2-circle-fill", "regular");
pub const Icon2Square: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "2-square", "regular");
pub const Icon2SquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "2-square-fill", "regular");
pub const Icon3Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "3-circle", "regular");
pub const Icon3CircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "3-circle-fill", "regular");
pub const Icon3Square: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "3-square", "regular");
pub const Icon3SquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "3-square-fill", "regular");
pub const Icon4Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "4-circle", "regular");
pub const Icon4CircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "4-circle-fill", "regular");
pub const Icon4Square: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "4-square", "regular");
pub const Icon4SquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "4-square-fill", "regular");
pub const Icon5Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "5-circle", "regular");
pub const Icon5CircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "5-circle-fill", "regular");
pub const Icon5Square: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "5-square", "regular");
pub const Icon5SquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "5-square-fill", "regular");
pub const Icon6Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "6-circle", "regular");
pub const Icon6CircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "6-circle-fill", "regular");
pub const Icon6Square: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "6-square", "regular");
pub const Icon6SquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "6-square-fill", "regular");
pub const Icon7Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "7-circle", "regular");
pub const Icon7CircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "7-circle-fill", "regular");
pub const Icon7Square: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "7-square", "regular");
pub const Icon7SquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "7-square-fill", "regular");
pub const Icon8Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "8-circle", "regular");
pub const Icon8CircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "8-circle-fill", "regular");
pub const Icon8Square: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "8-square", "regular");
pub const Icon8SquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "8-square-fill", "regular");
pub const Icon9Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "9-circle", "regular");
pub const Icon9CircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "9-circle-fill", "regular");
pub const Icon9Square: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "9-square", "regular");
pub const Icon9SquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "9-square-fill", "regular");
pub const Activity: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "activity", "regular");
pub const Airplane: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "airplane", "regular");
pub const AirplaneEngines: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "airplane-engines", "regular");
pub const AirplaneEnginesFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "airplane-engines-fill", "regular");
pub const AirplaneFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "airplane-fill", "regular");
pub const Alarm: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "alarm", "regular");
pub const AlarmFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "alarm-fill", "regular");
pub const Alexa: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "alexa", "regular");
pub const AlignBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "align-bottom", "regular");
pub const AlignCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "align-center", "regular");
pub const AlignEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "align-end", "regular");
pub const AlignMiddle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "align-middle", "regular");
pub const AlignStart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "align-start", "regular");
pub const AlignTop: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "align-top", "regular");
pub const Alipay: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "alipay", "regular");
pub const Alphabet: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "alphabet", "regular");
pub const AlphabetUppercase: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "alphabet-uppercase", "regular");
pub const Alt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "alt", "regular");
pub const Amazon: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "amazon", "regular");
pub const Amd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "amd", "regular");
pub const Android: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "android", "regular");
pub const Android2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "android2", "regular");
pub const Anthropic: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "anthropic", "regular");
pub const App: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "app", "regular");
pub const AppIndicator: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "app-indicator", "regular");
pub const Apple: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "apple", "regular");
pub const AppleMusic: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "apple-music", "regular");
pub const Archive: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "archive", "regular");
pub const ArchiveFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "archive-fill", "regular");
pub const Arrow90degDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-90deg-down", "regular");
pub const Arrow90degLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-90deg-left", "regular");
pub const Arrow90degRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-90deg-right", "regular");
pub const Arrow90degUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-90deg-up", "regular");
pub const ArrowBarDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-bar-down", "regular");
pub const ArrowBarLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-bar-left", "regular");
pub const ArrowBarRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-bar-right", "regular");
pub const ArrowBarUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-bar-up", "regular");
pub const ArrowClockwise: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-clockwise", "regular");
pub const ArrowCounterclockwise: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-counterclockwise", "regular");
pub const ArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down", "regular");
pub const ArrowDownCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-circle", "regular");
pub const ArrowDownCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-circle-fill", "regular");
pub const ArrowDownLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-left", "regular");
pub const ArrowDownLeftCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-left-circle", "regular");
pub const ArrowDownLeftCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-left-circle-fill", "regular");
pub const ArrowDownLeftSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-left-square", "regular");
pub const ArrowDownLeftSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-left-square-fill", "regular");
pub const ArrowDownRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-right", "regular");
pub const ArrowDownRightCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-right-circle", "regular");
pub const ArrowDownRightCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-right-circle-fill", "regular");
pub const ArrowDownRightSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-right-square", "regular");
pub const ArrowDownRightSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-right-square-fill", "regular");
pub const ArrowDownShort: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-short", "regular");
pub const ArrowDownSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-square", "regular");
pub const ArrowDownSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-square-fill", "regular");
pub const ArrowDownUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-down-up", "regular");
pub const ArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-left", "regular");
pub const ArrowLeftCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-left-circle", "regular");
pub const ArrowLeftCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-left-circle-fill", "regular");
pub const ArrowLeftRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-left-right", "regular");
pub const ArrowLeftShort: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-left-short", "regular");
pub const ArrowLeftSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-left-square", "regular");
pub const ArrowLeftSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-left-square-fill", "regular");
pub const ArrowRepeat: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-repeat", "regular");
pub const ArrowReturnLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-return-left", "regular");
pub const ArrowReturnRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-return-right", "regular");
pub const ArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-right", "regular");
pub const ArrowRightCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-right-circle", "regular");
pub const ArrowRightCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-right-circle-fill", "regular");
pub const ArrowRightShort: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-right-short", "regular");
pub const ArrowRightSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-right-square", "regular");
pub const ArrowRightSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-right-square-fill", "regular");
pub const ArrowThroughHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-through-heart", "regular");
pub const ArrowThroughHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-through-heart-fill", "regular");
pub const ArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up", "regular");
pub const ArrowUpCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-circle", "regular");
pub const ArrowUpCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-circle-fill", "regular");
pub const ArrowUpLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-left", "regular");
pub const ArrowUpLeftCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-left-circle", "regular");
pub const ArrowUpLeftCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-left-circle-fill", "regular");
pub const ArrowUpLeftSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-left-square", "regular");
pub const ArrowUpLeftSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-left-square-fill", "regular");
pub const ArrowUpRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-right", "regular");
pub const ArrowUpRightCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-right-circle", "regular");
pub const ArrowUpRightCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-right-circle-fill", "regular");
pub const ArrowUpRightSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-right-square", "regular");
pub const ArrowUpRightSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-right-square-fill", "regular");
pub const ArrowUpShort: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-short", "regular");
pub const ArrowUpSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-square", "regular");
pub const ArrowUpSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrow-up-square-fill", "regular");
pub const Arrows: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrows", "regular");
pub const ArrowsAngleContract: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrows-angle-contract", "regular");
pub const ArrowsAngleExpand: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrows-angle-expand", "regular");
pub const ArrowsCollapse: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrows-collapse", "regular");
pub const ArrowsCollapseVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrows-collapse-vertical", "regular");
pub const ArrowsExpand: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrows-expand", "regular");
pub const ArrowsExpandVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrows-expand-vertical", "regular");
pub const ArrowsFullscreen: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrows-fullscreen", "regular");
pub const ArrowsMove: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrows-move", "regular");
pub const ArrowsVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "arrows-vertical", "regular");
pub const AspectRatio: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "aspect-ratio", "regular");
pub const AspectRatioFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "aspect-ratio-fill", "regular");
pub const Asterisk: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "asterisk", "regular");
pub const At: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "at", "regular");
pub const Award: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "award", "regular");
pub const AwardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "award-fill", "regular");
pub const Back: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "back", "regular");
pub const Backpack: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "backpack", "regular");
pub const BackpackFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "backpack-fill", "regular");
pub const Backpack2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "backpack2", "regular");
pub const Backpack2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "backpack2-fill", "regular");
pub const Backpack3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "backpack3", "regular");
pub const Backpack3Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "backpack3-fill", "regular");
pub const Backpack4: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "backpack4", "regular");
pub const Backpack4Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "backpack4-fill", "regular");
pub const Backspace: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "backspace", "regular");
pub const BackspaceFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "backspace-fill", "regular");
pub const BackspaceReverse: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "backspace-reverse", "regular");
pub const BackspaceReverseFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "backspace-reverse-fill", "regular");
pub const Badge3d: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-3d", "regular");
pub const Badge3dFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-3d-fill", "regular");
pub const Badge4k: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-4k", "regular");
pub const Badge4kFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-4k-fill", "regular");
pub const Badge8k: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-8k", "regular");
pub const Badge8kFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-8k-fill", "regular");
pub const BadgeAd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-ad", "regular");
pub const BadgeAdFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-ad-fill", "regular");
pub const BadgeAr: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-ar", "regular");
pub const BadgeArFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-ar-fill", "regular");
pub const BadgeCc: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-cc", "regular");
pub const BadgeCcFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-cc-fill", "regular");
pub const BadgeHd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-hd", "regular");
pub const BadgeHdFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-hd-fill", "regular");
pub const BadgeSd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-sd", "regular");
pub const BadgeSdFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-sd-fill", "regular");
pub const BadgeTm: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-tm", "regular");
pub const BadgeTmFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-tm-fill", "regular");
pub const BadgeVo: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-vo", "regular");
pub const BadgeVoFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-vo-fill", "regular");
pub const BadgeVr: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-vr", "regular");
pub const BadgeVrFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-vr-fill", "regular");
pub const BadgeWc: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-wc", "regular");
pub const BadgeWcFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "badge-wc-fill", "regular");
pub const Bag: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bag", "regular");
pub const BagCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bag-check", "regular");
pub const BagCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bag-check-fill", "regular");
pub const BagDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bag-dash", "regular");
pub const BagDashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bag-dash-fill", "regular");
pub const BagFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bag-fill", "regular");
pub const BagHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bag-heart", "regular");
pub const BagHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bag-heart-fill", "regular");
pub const BagPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bag-plus", "regular");
pub const BagPlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bag-plus-fill", "regular");
pub const BagX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bag-x", "regular");
pub const BagXFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bag-x-fill", "regular");
pub const Balloon: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "balloon", "regular");
pub const BalloonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "balloon-fill", "regular");
pub const BalloonHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "balloon-heart", "regular");
pub const BalloonHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "balloon-heart-fill", "regular");
pub const Ban: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ban", "regular");
pub const BanFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ban-fill", "regular");
pub const Bandaid: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bandaid", "regular");
pub const BandaidFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bandaid-fill", "regular");
pub const Bank: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bank", "regular");
pub const Bank2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bank2", "regular");
pub const BarChart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bar-chart", "regular");
pub const BarChartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bar-chart-fill", "regular");
pub const BarChartLine: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bar-chart-line", "regular");
pub const BarChartLineFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bar-chart-line-fill", "regular");
pub const BarChartSteps: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bar-chart-steps", "regular");
pub const Basket: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "basket", "regular");
pub const BasketFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "basket-fill", "regular");
pub const Basket2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "basket2", "regular");
pub const Basket2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "basket2-fill", "regular");
pub const Basket3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "basket3", "regular");
pub const Basket3Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "basket3-fill", "regular");
pub const Battery: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "battery", "regular");
pub const BatteryCharging: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "battery-charging", "regular");
pub const BatteryFull: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "battery-full", "regular");
pub const BatteryHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "battery-half", "regular");
pub const BatteryLow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "battery-low", "regular");
pub const Beaker: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "beaker", "regular");
pub const BeakerFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "beaker-fill", "regular");
pub const Behance: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "behance", "regular");
pub const Bell: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bell", "regular");
pub const BellFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bell-fill", "regular");
pub const BellSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bell-slash", "regular");
pub const BellSlashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bell-slash-fill", "regular");
pub const Bezier: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bezier", "regular");
pub const Bezier2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bezier2", "regular");
pub const Bicycle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bicycle", "regular");
pub const Bing: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bing", "regular");
pub const Binoculars: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "binoculars", "regular");
pub const BinocularsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "binoculars-fill", "regular");
pub const BlockquoteLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "blockquote-left", "regular");
pub const BlockquoteRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "blockquote-right", "regular");
pub const Bluesky: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bluesky", "regular");
pub const Bluetooth: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bluetooth", "regular");
pub const BodyText: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "body-text", "regular");
pub const Book: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "book", "regular");
pub const BookFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "book-fill", "regular");
pub const BookHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "book-half", "regular");
pub const Bookmark: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark", "regular");
pub const BookmarkCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-check", "regular");
pub const BookmarkCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-check-fill", "regular");
pub const BookmarkDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-dash", "regular");
pub const BookmarkDashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-dash-fill", "regular");
pub const BookmarkFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-fill", "regular");
pub const BookmarkHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-heart", "regular");
pub const BookmarkHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-heart-fill", "regular");
pub const BookmarkPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-plus", "regular");
pub const BookmarkPlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-plus-fill", "regular");
pub const BookmarkStar: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-star", "regular");
pub const BookmarkStarFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-star-fill", "regular");
pub const BookmarkX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-x", "regular");
pub const BookmarkXFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmark-x-fill", "regular");
pub const Bookmarks: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmarks", "regular");
pub const BookmarksFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookmarks-fill", "regular");
pub const Bookshelf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bookshelf", "regular");
pub const Boombox: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "boombox", "regular");
pub const BoomboxFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "boombox-fill", "regular");
pub const Bootstrap: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bootstrap", "regular");
pub const BootstrapFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bootstrap-fill", "regular");
pub const BootstrapReboot: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bootstrap-reboot", "regular");
pub const Border: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "border", "regular");
pub const BorderAll: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "border-all", "regular");
pub const BorderBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "border-bottom", "regular");
pub const BorderCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "border-center", "regular");
pub const BorderInner: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "border-inner", "regular");
pub const BorderLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "border-left", "regular");
pub const BorderMiddle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "border-middle", "regular");
pub const BorderOuter: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "border-outer", "regular");
pub const BorderRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "border-right", "regular");
pub const BorderStyle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "border-style", "regular");
pub const BorderTop: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "border-top", "regular");
pub const BorderWidth: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "border-width", "regular");
pub const BoundingBox: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bounding-box", "regular");
pub const BoundingBoxCircles: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bounding-box-circles", "regular");
pub const Box: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box", "regular");
pub const BoxArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-down", "regular");
pub const BoxArrowDownLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-down-left", "regular");
pub const BoxArrowDownRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-down-right", "regular");
pub const BoxArrowInDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-in-down", "regular");
pub const BoxArrowInDownLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-in-down-left", "regular");
pub const BoxArrowInDownRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-in-down-right", "regular");
pub const BoxArrowInLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-in-left", "regular");
pub const BoxArrowInRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-in-right", "regular");
pub const BoxArrowInUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-in-up", "regular");
pub const BoxArrowInUpLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-in-up-left", "regular");
pub const BoxArrowInUpRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-in-up-right", "regular");
pub const BoxArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-left", "regular");
pub const BoxArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-right", "regular");
pub const BoxArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-up", "regular");
pub const BoxArrowUpLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-up-left", "regular");
pub const BoxArrowUpRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-arrow-up-right", "regular");
pub const BoxFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-fill", "regular");
pub const BoxSeam: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-seam", "regular");
pub const BoxSeamFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box-seam-fill", "regular");
pub const Box2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box2", "regular");
pub const Box2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box2-fill", "regular");
pub const Box2Heart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box2-heart", "regular");
pub const Box2HeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "box2-heart-fill", "regular");
pub const Boxes: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "boxes", "regular");
pub const Braces: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "braces", "regular");
pub const BracesAsterisk: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "braces-asterisk", "regular");
pub const Bricks: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bricks", "regular");
pub const Briefcase: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "briefcase", "regular");
pub const BriefcaseFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "briefcase-fill", "regular");
pub const BrightnessAltHigh: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "brightness-alt-high", "regular");
pub const BrightnessAltHighFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "brightness-alt-high-fill", "regular");
pub const BrightnessAltLow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "brightness-alt-low", "regular");
pub const BrightnessAltLowFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "brightness-alt-low-fill", "regular");
pub const BrightnessHigh: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "brightness-high", "regular");
pub const BrightnessHighFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "brightness-high-fill", "regular");
pub const BrightnessLow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "brightness-low", "regular");
pub const BrightnessLowFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "brightness-low-fill", "regular");
pub const Brilliance: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "brilliance", "regular");
pub const Broadcast: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "broadcast", "regular");
pub const BroadcastPin: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "broadcast-pin", "regular");
pub const BrowserChrome: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "browser-chrome", "regular");
pub const BrowserEdge: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "browser-edge", "regular");
pub const BrowserFirefox: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "browser-firefox", "regular");
pub const BrowserSafari: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "browser-safari", "regular");
pub const Brush: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "brush", "regular");
pub const BrushFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "brush-fill", "regular");
pub const Bucket: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bucket", "regular");
pub const BucketFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bucket-fill", "regular");
pub const Bug: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bug", "regular");
pub const BugFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bug-fill", "regular");
pub const Building: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building", "regular");
pub const BuildingAdd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-add", "regular");
pub const BuildingCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-check", "regular");
pub const BuildingDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-dash", "regular");
pub const BuildingDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-down", "regular");
pub const BuildingExclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-exclamation", "regular");
pub const BuildingFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-fill", "regular");
pub const BuildingFillAdd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-fill-add", "regular");
pub const BuildingFillCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-fill-check", "regular");
pub const BuildingFillDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-fill-dash", "regular");
pub const BuildingFillDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-fill-down", "regular");
pub const BuildingFillExclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-fill-exclamation", "regular");
pub const BuildingFillGear: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-fill-gear", "regular");
pub const BuildingFillLock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-fill-lock", "regular");
pub const BuildingFillSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-fill-slash", "regular");
pub const BuildingFillUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-fill-up", "regular");
pub const BuildingFillX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-fill-x", "regular");
pub const BuildingGear: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-gear", "regular");
pub const BuildingLock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-lock", "regular");
pub const BuildingSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-slash", "regular");
pub const BuildingUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-up", "regular");
pub const BuildingX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "building-x", "regular");
pub const Buildings: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "buildings", "regular");
pub const BuildingsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "buildings-fill", "regular");
pub const Bullseye: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bullseye", "regular");
pub const BusFront: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bus-front", "regular");
pub const BusFrontFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "bus-front-fill", "regular");
pub const CCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "c-circle", "regular");
pub const CCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "c-circle-fill", "regular");
pub const CSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "c-square", "regular");
pub const CSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "c-square-fill", "regular");
pub const Cake: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cake", "regular");
pub const CakeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cake-fill", "regular");
pub const Cake2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cake2", "regular");
pub const Cake2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cake2-fill", "regular");
pub const Calculator: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calculator", "regular");
pub const CalculatorFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calculator-fill", "regular");
pub const Calendar: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar", "regular");
pub const CalendarCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-check", "regular");
pub const CalendarCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-check-fill", "regular");
pub const CalendarDate: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-date", "regular");
pub const CalendarDateFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-date-fill", "regular");
pub const CalendarDay: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-day", "regular");
pub const CalendarDayFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-day-fill", "regular");
pub const CalendarEvent: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-event", "regular");
pub const CalendarEventFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-event-fill", "regular");
pub const CalendarFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-fill", "regular");
pub const CalendarHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-heart", "regular");
pub const CalendarHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-heart-fill", "regular");
pub const CalendarMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-minus", "regular");
pub const CalendarMinusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-minus-fill", "regular");
pub const CalendarMonth: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-month", "regular");
pub const CalendarMonthFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-month-fill", "regular");
pub const CalendarPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-plus", "regular");
pub const CalendarPlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-plus-fill", "regular");
pub const CalendarRange: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-range", "regular");
pub const CalendarRangeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-range-fill", "regular");
pub const CalendarWeek: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-week", "regular");
pub const CalendarWeekFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-week-fill", "regular");
pub const CalendarX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-x", "regular");
pub const CalendarXFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar-x-fill", "regular");
pub const Calendar2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2", "regular");
pub const Calendar2Check: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-check", "regular");
pub const Calendar2CheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-check-fill", "regular");
pub const Calendar2Date: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-date", "regular");
pub const Calendar2DateFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-date-fill", "regular");
pub const Calendar2Day: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-day", "regular");
pub const Calendar2DayFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-day-fill", "regular");
pub const Calendar2Event: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-event", "regular");
pub const Calendar2EventFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-event-fill", "regular");
pub const Calendar2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-fill", "regular");
pub const Calendar2Heart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-heart", "regular");
pub const Calendar2HeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-heart-fill", "regular");
pub const Calendar2Minus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-minus", "regular");
pub const Calendar2MinusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-minus-fill", "regular");
pub const Calendar2Month: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-month", "regular");
pub const Calendar2MonthFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-month-fill", "regular");
pub const Calendar2Plus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-plus", "regular");
pub const Calendar2PlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-plus-fill", "regular");
pub const Calendar2Range: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-range", "regular");
pub const Calendar2RangeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-range-fill", "regular");
pub const Calendar2Week: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-week", "regular");
pub const Calendar2WeekFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-week-fill", "regular");
pub const Calendar2X: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-x", "regular");
pub const Calendar2XFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar2-x-fill", "regular");
pub const Calendar3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar3", "regular");
pub const Calendar3Event: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar3-event", "regular");
pub const Calendar3EventFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar3-event-fill", "regular");
pub const Calendar3Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar3-fill", "regular");
pub const Calendar3Range: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar3-range", "regular");
pub const Calendar3RangeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar3-range-fill", "regular");
pub const Calendar3Week: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar3-week", "regular");
pub const Calendar3WeekFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar3-week-fill", "regular");
pub const Calendar4: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar4", "regular");
pub const Calendar4Event: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar4-event", "regular");
pub const Calendar4Range: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar4-range", "regular");
pub const Calendar4Week: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "calendar4-week", "regular");
pub const Camera: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "camera", "regular");
pub const CameraFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "camera-fill", "regular");
pub const CameraReels: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "camera-reels", "regular");
pub const CameraReelsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "camera-reels-fill", "regular");
pub const CameraVideo: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "camera-video", "regular");
pub const CameraVideoFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "camera-video-fill", "regular");
pub const CameraVideoOff: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "camera-video-off", "regular");
pub const CameraVideoOffFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "camera-video-off-fill", "regular");
pub const Camera2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "camera2", "regular");
pub const Capslock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "capslock", "regular");
pub const CapslockFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "capslock-fill", "regular");
pub const Capsule: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "capsule", "regular");
pub const CapsulePill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "capsule-pill", "regular");
pub const CarFront: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "car-front", "regular");
pub const CarFrontFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "car-front-fill", "regular");
pub const CardChecklist: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "card-checklist", "regular");
pub const CardHeading: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "card-heading", "regular");
pub const CardImage: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "card-image", "regular");
pub const CardList: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "card-list", "regular");
pub const CardText: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "card-text", "regular");
pub const CaretDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-down", "regular");
pub const CaretDownFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-down-fill", "regular");
pub const CaretDownSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-down-square", "regular");
pub const CaretDownSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-down-square-fill", "regular");
pub const CaretLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-left", "regular");
pub const CaretLeftFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-left-fill", "regular");
pub const CaretLeftSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-left-square", "regular");
pub const CaretLeftSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-left-square-fill", "regular");
pub const CaretRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-right", "regular");
pub const CaretRightFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-right-fill", "regular");
pub const CaretRightSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-right-square", "regular");
pub const CaretRightSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-right-square-fill", "regular");
pub const CaretUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-up", "regular");
pub const CaretUpFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-up-fill", "regular");
pub const CaretUpSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-up-square", "regular");
pub const CaretUpSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "caret-up-square-fill", "regular");
pub const Cart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart", "regular");
pub const CartCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart-check", "regular");
pub const CartCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart-check-fill", "regular");
pub const CartDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart-dash", "regular");
pub const CartDashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart-dash-fill", "regular");
pub const CartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart-fill", "regular");
pub const CartPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart-plus", "regular");
pub const CartPlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart-plus-fill", "regular");
pub const CartX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart-x", "regular");
pub const CartXFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart-x-fill", "regular");
pub const Cart2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart2", "regular");
pub const Cart3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart3", "regular");
pub const Cart4: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cart4", "regular");
pub const Cash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cash", "regular");
pub const CashCoin: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cash-coin", "regular");
pub const CashStack: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cash-stack", "regular");
pub const Cassette: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cassette", "regular");
pub const CassetteFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cassette-fill", "regular");
pub const Cast: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cast", "regular");
pub const CcCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cc-circle", "regular");
pub const CcCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cc-circle-fill", "regular");
pub const CcSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cc-square", "regular");
pub const CcSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cc-square-fill", "regular");
pub const Chat: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat", "regular");
pub const ChatDots: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-dots", "regular");
pub const ChatDotsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-dots-fill", "regular");
pub const ChatFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-fill", "regular");
pub const ChatHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-heart", "regular");
pub const ChatHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-heart-fill", "regular");
pub const ChatLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-left", "regular");
pub const ChatLeftDots: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-left-dots", "regular");
pub const ChatLeftDotsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-left-dots-fill", "regular");
pub const ChatLeftFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-left-fill", "regular");
pub const ChatLeftHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-left-heart", "regular");
pub const ChatLeftHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-left-heart-fill", "regular");
pub const ChatLeftQuote: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-left-quote", "regular");
pub const ChatLeftQuoteFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-left-quote-fill", "regular");
pub const ChatLeftText: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-left-text", "regular");
pub const ChatLeftTextFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-left-text-fill", "regular");
pub const ChatQuote: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-quote", "regular");
pub const ChatQuoteFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-quote-fill", "regular");
pub const ChatRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-right", "regular");
pub const ChatRightDots: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-right-dots", "regular");
pub const ChatRightDotsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-right-dots-fill", "regular");
pub const ChatRightFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-right-fill", "regular");
pub const ChatRightHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-right-heart", "regular");
pub const ChatRightHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-right-heart-fill", "regular");
pub const ChatRightQuote: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-right-quote", "regular");
pub const ChatRightQuoteFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-right-quote-fill", "regular");
pub const ChatRightText: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-right-text", "regular");
pub const ChatRightTextFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-right-text-fill", "regular");
pub const ChatSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-square", "regular");
pub const ChatSquareDots: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-square-dots", "regular");
pub const ChatSquareDotsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-square-dots-fill", "regular");
pub const ChatSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-square-fill", "regular");
pub const ChatSquareHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-square-heart", "regular");
pub const ChatSquareHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-square-heart-fill", "regular");
pub const ChatSquareQuote: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-square-quote", "regular");
pub const ChatSquareQuoteFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-square-quote-fill", "regular");
pub const ChatSquareText: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-square-text", "regular");
pub const ChatSquareTextFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-square-text-fill", "regular");
pub const ChatText: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-text", "regular");
pub const ChatTextFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chat-text-fill", "regular");
pub const Check: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "check", "regular");
pub const CheckAll: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "check-all", "regular");
pub const CheckCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "check-circle", "regular");
pub const CheckCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "check-circle-fill", "regular");
pub const CheckLg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "check-lg", "regular");
pub const CheckSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "check-square", "regular");
pub const CheckSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "check-square-fill", "regular");
pub const Check2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "check2", "regular");
pub const Check2All: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "check2-all", "regular");
pub const Check2Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "check2-circle", "regular");
pub const Check2Square: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "check2-square", "regular");
pub const ChevronBarContract: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-bar-contract", "regular");
pub const ChevronBarDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-bar-down", "regular");
pub const ChevronBarExpand: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-bar-expand", "regular");
pub const ChevronBarLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-bar-left", "regular");
pub const ChevronBarRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-bar-right", "regular");
pub const ChevronBarUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-bar-up", "regular");
pub const ChevronCompactDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-compact-down", "regular");
pub const ChevronCompactLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-compact-left", "regular");
pub const ChevronCompactRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-compact-right", "regular");
pub const ChevronCompactUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-compact-up", "regular");
pub const ChevronContract: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-contract", "regular");
pub const ChevronDoubleDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-double-down", "regular");
pub const ChevronDoubleLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-double-left", "regular");
pub const ChevronDoubleRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-double-right", "regular");
pub const ChevronDoubleUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-double-up", "regular");
pub const ChevronDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-down", "regular");
pub const ChevronExpand: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-expand", "regular");
pub const ChevronLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-left", "regular");
pub const ChevronRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-right", "regular");
pub const ChevronUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "chevron-up", "regular");
pub const Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "circle", "regular");
pub const CircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "circle-fill", "regular");
pub const CircleHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "circle-half", "regular");
pub const CircleSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "circle-square", "regular");
pub const Claude: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "claude", "regular");
pub const Clipboard: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard", "regular");
pub const ClipboardCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-check", "regular");
pub const ClipboardCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-check-fill", "regular");
pub const ClipboardData: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-data", "regular");
pub const ClipboardDataFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-data-fill", "regular");
pub const ClipboardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-fill", "regular");
pub const ClipboardHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-heart", "regular");
pub const ClipboardHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-heart-fill", "regular");
pub const ClipboardMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-minus", "regular");
pub const ClipboardMinusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-minus-fill", "regular");
pub const ClipboardPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-plus", "regular");
pub const ClipboardPlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-plus-fill", "regular");
pub const ClipboardPulse: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-pulse", "regular");
pub const ClipboardX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-x", "regular");
pub const ClipboardXFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard-x-fill", "regular");
pub const Clipboard2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2", "regular");
pub const Clipboard2Check: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-check", "regular");
pub const Clipboard2CheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-check-fill", "regular");
pub const Clipboard2Data: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-data", "regular");
pub const Clipboard2DataFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-data-fill", "regular");
pub const Clipboard2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-fill", "regular");
pub const Clipboard2Heart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-heart", "regular");
pub const Clipboard2HeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-heart-fill", "regular");
pub const Clipboard2Minus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-minus", "regular");
pub const Clipboard2MinusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-minus-fill", "regular");
pub const Clipboard2Plus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-plus", "regular");
pub const Clipboard2PlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-plus-fill", "regular");
pub const Clipboard2Pulse: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-pulse", "regular");
pub const Clipboard2PulseFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-pulse-fill", "regular");
pub const Clipboard2X: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-x", "regular");
pub const Clipboard2XFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clipboard2-x-fill", "regular");
pub const Clock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clock", "regular");
pub const ClockFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clock-fill", "regular");
pub const ClockHistory: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clock-history", "regular");
pub const Cloud: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud", "regular");
pub const CloudArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-arrow-down", "regular");
pub const CloudArrowDownFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-arrow-down-fill", "regular");
pub const CloudArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-arrow-up", "regular");
pub const CloudArrowUpFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-arrow-up-fill", "regular");
pub const CloudCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-check", "regular");
pub const CloudCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-check-fill", "regular");
pub const CloudDownload: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-download", "regular");
pub const CloudDownloadFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-download-fill", "regular");
pub const CloudDrizzle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-drizzle", "regular");
pub const CloudDrizzleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-drizzle-fill", "regular");
pub const CloudFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-fill", "regular");
pub const CloudFog: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-fog", "regular");
pub const CloudFogFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-fog-fill", "regular");
pub const CloudFog2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-fog2", "regular");
pub const CloudFog2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-fog2-fill", "regular");
pub const CloudHail: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-hail", "regular");
pub const CloudHailFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-hail-fill", "regular");
pub const CloudHaze: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-haze", "regular");
pub const CloudHazeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-haze-fill", "regular");
pub const CloudHaze2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-haze2", "regular");
pub const CloudHaze2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-haze2-fill", "regular");
pub const CloudLightning: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-lightning", "regular");
pub const CloudLightningFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-lightning-fill", "regular");
pub const CloudLightningRain: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-lightning-rain", "regular");
pub const CloudLightningRainFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-lightning-rain-fill", "regular");
pub const CloudMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-minus", "regular");
pub const CloudMinusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-minus-fill", "regular");
pub const CloudMoon: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-moon", "regular");
pub const CloudMoonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-moon-fill", "regular");
pub const CloudPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-plus", "regular");
pub const CloudPlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-plus-fill", "regular");
pub const CloudRain: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-rain", "regular");
pub const CloudRainFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-rain-fill", "regular");
pub const CloudRainHeavy: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-rain-heavy", "regular");
pub const CloudRainHeavyFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-rain-heavy-fill", "regular");
pub const CloudSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-slash", "regular");
pub const CloudSlashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-slash-fill", "regular");
pub const CloudSleet: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-sleet", "regular");
pub const CloudSleetFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-sleet-fill", "regular");
pub const CloudSnow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-snow", "regular");
pub const CloudSnowFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-snow-fill", "regular");
pub const CloudSun: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-sun", "regular");
pub const CloudSunFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-sun-fill", "regular");
pub const CloudUpload: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-upload", "regular");
pub const CloudUploadFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloud-upload-fill", "regular");
pub const Clouds: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clouds", "regular");
pub const CloudsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "clouds-fill", "regular");
pub const Cloudy: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloudy", "regular");
pub const CloudyFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cloudy-fill", "regular");
pub const Code: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "code", "regular");
pub const CodeSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "code-slash", "regular");
pub const CodeSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "code-square", "regular");
pub const Coin: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "coin", "regular");
pub const Collection: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "collection", "regular");
pub const CollectionFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "collection-fill", "regular");
pub const CollectionPlay: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "collection-play", "regular");
pub const CollectionPlayFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "collection-play-fill", "regular");
pub const Columns: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "columns", "regular");
pub const ColumnsGap: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "columns-gap", "regular");
pub const Command: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "command", "regular");
pub const Compass: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "compass", "regular");
pub const CompassFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "compass-fill", "regular");
pub const Cone: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cone", "regular");
pub const ConeStriped: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cone-striped", "regular");
pub const Controller: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "controller", "regular");
pub const Cookie: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cookie", "regular");
pub const Copy: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "copy", "regular");
pub const Cpu: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cpu", "regular");
pub const CpuFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cpu-fill", "regular");
pub const CreditCard: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "credit-card", "regular");
pub const CreditCard2Back: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "credit-card-2-back", "regular");
pub const CreditCard2BackFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "credit-card-2-back-fill", "regular");
pub const CreditCard2Front: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "credit-card-2-front", "regular");
pub const CreditCard2FrontFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "credit-card-2-front-fill", "regular");
pub const CreditCardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "credit-card-fill", "regular");
pub const Crop: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "crop", "regular");
pub const Crosshair: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "crosshair", "regular");
pub const Crosshair2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "crosshair2", "regular");
pub const Css: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "css", "regular");
pub const Cup: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cup", "regular");
pub const CupFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cup-fill", "regular");
pub const CupHot: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cup-hot", "regular");
pub const CupHotFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cup-hot-fill", "regular");
pub const CupStraw: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cup-straw", "regular");
pub const CurrencyBitcoin: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "currency-bitcoin", "regular");
pub const CurrencyDollar: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "currency-dollar", "regular");
pub const CurrencyEuro: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "currency-euro", "regular");
pub const CurrencyExchange: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "currency-exchange", "regular");
pub const CurrencyPound: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "currency-pound", "regular");
pub const CurrencyRupee: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "currency-rupee", "regular");
pub const CurrencyYen: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "currency-yen", "regular");
pub const Cursor: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cursor", "regular");
pub const CursorFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cursor-fill", "regular");
pub const CursorText: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "cursor-text", "regular");
pub const Dash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dash", "regular");
pub const DashCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dash-circle", "regular");
pub const DashCircleDotted: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dash-circle-dotted", "regular");
pub const DashCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dash-circle-fill", "regular");
pub const DashLg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dash-lg", "regular");
pub const DashSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dash-square", "regular");
pub const DashSquareDotted: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dash-square-dotted", "regular");
pub const DashSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dash-square-fill", "regular");
pub const Database: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database", "regular");
pub const DatabaseAdd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-add", "regular");
pub const DatabaseCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-check", "regular");
pub const DatabaseDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-dash", "regular");
pub const DatabaseDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-down", "regular");
pub const DatabaseExclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-exclamation", "regular");
pub const DatabaseFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-fill", "regular");
pub const DatabaseFillAdd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-fill-add", "regular");
pub const DatabaseFillCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-fill-check", "regular");
pub const DatabaseFillDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-fill-dash", "regular");
pub const DatabaseFillDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-fill-down", "regular");
pub const DatabaseFillExclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-fill-exclamation", "regular");
pub const DatabaseFillGear: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-fill-gear", "regular");
pub const DatabaseFillLock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-fill-lock", "regular");
pub const DatabaseFillSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-fill-slash", "regular");
pub const DatabaseFillUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-fill-up", "regular");
pub const DatabaseFillX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-fill-x", "regular");
pub const DatabaseGear: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-gear", "regular");
pub const DatabaseLock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-lock", "regular");
pub const DatabaseSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-slash", "regular");
pub const DatabaseUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-up", "regular");
pub const DatabaseX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "database-x", "regular");
pub const DeviceHdd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "device-hdd", "regular");
pub const DeviceHddFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "device-hdd-fill", "regular");
pub const DeviceSsd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "device-ssd", "regular");
pub const DeviceSsdFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "device-ssd-fill", "regular");
pub const Diagram2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "diagram-2", "regular");
pub const Diagram2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "diagram-2-fill", "regular");
pub const Diagram3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "diagram-3", "regular");
pub const Diagram3Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "diagram-3-fill", "regular");
pub const Diamond: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "diamond", "regular");
pub const DiamondFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "diamond-fill", "regular");
pub const DiamondHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "diamond-half", "regular");
pub const Dice1: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dice-1", "regular");
pub const Dice1Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dice-1-fill", "regular");
pub const Dice2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dice-2", "regular");
pub const Dice2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dice-2-fill", "regular");
pub const Dice3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dice-3", "regular");
pub const Dice3Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dice-3-fill", "regular");
pub const Dice4: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dice-4", "regular");
pub const Dice4Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dice-4-fill", "regular");
pub const Dice5: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dice-5", "regular");
pub const Dice5Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dice-5-fill", "regular");
pub const Dice6: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dice-6", "regular");
pub const Dice6Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dice-6-fill", "regular");
pub const Disc: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "disc", "regular");
pub const DiscFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "disc-fill", "regular");
pub const Discord: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "discord", "regular");
pub const Display: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "display", "regular");
pub const DisplayFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "display-fill", "regular");
pub const Displayport: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "displayport", "regular");
pub const DisplayportFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "displayport-fill", "regular");
pub const DistributeHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "distribute-horizontal", "regular");
pub const DistributeVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "distribute-vertical", "regular");
pub const DoorClosed: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "door-closed", "regular");
pub const DoorClosedFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "door-closed-fill", "regular");
pub const DoorOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "door-open", "regular");
pub const DoorOpenFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "door-open-fill", "regular");
pub const Dot: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dot", "regular");
pub const Download: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "download", "regular");
pub const Dpad: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dpad", "regular");
pub const DpadFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dpad-fill", "regular");
pub const Dribbble: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dribbble", "regular");
pub const Dropbox: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "dropbox", "regular");
pub const Droplet: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "droplet", "regular");
pub const DropletFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "droplet-fill", "regular");
pub const DropletHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "droplet-half", "regular");
pub const Duffle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "duffle", "regular");
pub const DuffleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "duffle-fill", "regular");
pub const Ear: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ear", "regular");
pub const EarFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ear-fill", "regular");
pub const Earbuds: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "earbuds", "regular");
pub const Easel: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "easel", "regular");
pub const EaselFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "easel-fill", "regular");
pub const Easel2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "easel2", "regular");
pub const Easel2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "easel2-fill", "regular");
pub const Easel3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "easel3", "regular");
pub const Easel3Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "easel3-fill", "regular");
pub const Egg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "egg", "regular");
pub const EggFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "egg-fill", "regular");
pub const EggFried: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "egg-fried", "regular");
pub const Eject: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "eject", "regular");
pub const EjectFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "eject-fill", "regular");
pub const EmojiAngry: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-angry", "regular");
pub const EmojiAngryFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-angry-fill", "regular");
pub const EmojiAstonished: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-astonished", "regular");
pub const EmojiAstonishedFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-astonished-fill", "regular");
pub const EmojiDizzy: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-dizzy", "regular");
pub const EmojiDizzyFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-dizzy-fill", "regular");
pub const EmojiExpressionless: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-expressionless", "regular");
pub const EmojiExpressionlessFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-expressionless-fill", "regular");
pub const EmojiFrown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-frown", "regular");
pub const EmojiFrownFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-frown-fill", "regular");
pub const EmojiGrimace: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-grimace", "regular");
pub const EmojiGrimaceFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-grimace-fill", "regular");
pub const EmojiGrin: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-grin", "regular");
pub const EmojiGrinFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-grin-fill", "regular");
pub const EmojiHeartEyes: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-heart-eyes", "regular");
pub const EmojiHeartEyesFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-heart-eyes-fill", "regular");
pub const EmojiKiss: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-kiss", "regular");
pub const EmojiKissFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-kiss-fill", "regular");
pub const EmojiLaughing: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-laughing", "regular");
pub const EmojiLaughingFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-laughing-fill", "regular");
pub const EmojiNeutral: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-neutral", "regular");
pub const EmojiNeutralFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-neutral-fill", "regular");
pub const EmojiSmile: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-smile", "regular");
pub const EmojiSmileFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-smile-fill", "regular");
pub const EmojiSmileUpsideDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-smile-upside-down", "regular");
pub const EmojiSmileUpsideDownFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-smile-upside-down-fill", "regular");
pub const EmojiSunglasses: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-sunglasses", "regular");
pub const EmojiSunglassesFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-sunglasses-fill", "regular");
pub const EmojiSurprise: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-surprise", "regular");
pub const EmojiSurpriseFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-surprise-fill", "regular");
pub const EmojiTear: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-tear", "regular");
pub const EmojiTearFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-tear-fill", "regular");
pub const EmojiWink: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-wink", "regular");
pub const EmojiWinkFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "emoji-wink-fill", "regular");
pub const Envelope: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope", "regular");
pub const EnvelopeArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-arrow-down", "regular");
pub const EnvelopeArrowDownFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-arrow-down-fill", "regular");
pub const EnvelopeArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-arrow-up", "regular");
pub const EnvelopeArrowUpFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-arrow-up-fill", "regular");
pub const EnvelopeAt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-at", "regular");
pub const EnvelopeAtFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-at-fill", "regular");
pub const EnvelopeCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-check", "regular");
pub const EnvelopeCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-check-fill", "regular");
pub const EnvelopeDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-dash", "regular");
pub const EnvelopeDashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-dash-fill", "regular");
pub const EnvelopeExclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-exclamation", "regular");
pub const EnvelopeExclamationFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-exclamation-fill", "regular");
pub const EnvelopeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-fill", "regular");
pub const EnvelopeHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-heart", "regular");
pub const EnvelopeHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-heart-fill", "regular");
pub const EnvelopeOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-open", "regular");
pub const EnvelopeOpenFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-open-fill", "regular");
pub const EnvelopeOpenHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-open-heart", "regular");
pub const EnvelopeOpenHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-open-heart-fill", "regular");
pub const EnvelopePaper: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-paper", "regular");
pub const EnvelopePaperFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-paper-fill", "regular");
pub const EnvelopePaperHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-paper-heart", "regular");
pub const EnvelopePaperHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-paper-heart-fill", "regular");
pub const EnvelopePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-plus", "regular");
pub const EnvelopePlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-plus-fill", "regular");
pub const EnvelopeSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-slash", "regular");
pub const EnvelopeSlashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-slash-fill", "regular");
pub const EnvelopeX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-x", "regular");
pub const EnvelopeXFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "envelope-x-fill", "regular");
pub const Eraser: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "eraser", "regular");
pub const EraserFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "eraser-fill", "regular");
pub const Escape: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "escape", "regular");
pub const Ethernet: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ethernet", "regular");
pub const EvFront: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ev-front", "regular");
pub const EvFrontFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ev-front-fill", "regular");
pub const EvStation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ev-station", "regular");
pub const EvStationFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ev-station-fill", "regular");
pub const Exclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclamation", "regular");
pub const ExclamationCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclamation-circle", "regular");
pub const ExclamationCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclamation-circle-fill", "regular");
pub const ExclamationDiamond: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclamation-diamond", "regular");
pub const ExclamationDiamondFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclamation-diamond-fill", "regular");
pub const ExclamationLg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclamation-lg", "regular");
pub const ExclamationOctagon: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclamation-octagon", "regular");
pub const ExclamationOctagonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclamation-octagon-fill", "regular");
pub const ExclamationSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclamation-square", "regular");
pub const ExclamationSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclamation-square-fill", "regular");
pub const ExclamationTriangle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclamation-triangle", "regular");
pub const ExclamationTriangleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclamation-triangle-fill", "regular");
pub const Exclude: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exclude", "regular");
pub const Explicit: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "explicit", "regular");
pub const ExplicitFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "explicit-fill", "regular");
pub const Exposure: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "exposure", "regular");
pub const Eye: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "eye", "regular");
pub const EyeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "eye-fill", "regular");
pub const EyeSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "eye-slash", "regular");
pub const EyeSlashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "eye-slash-fill", "regular");
pub const Eyedropper: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "eyedropper", "regular");
pub const Eyeglasses: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "eyeglasses", "regular");
pub const Facebook: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "facebook", "regular");
pub const Fan: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fan", "regular");
pub const FastForward: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fast-forward", "regular");
pub const FastForwardBtn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fast-forward-btn", "regular");
pub const FastForwardBtnFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fast-forward-btn-fill", "regular");
pub const FastForwardCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fast-forward-circle", "regular");
pub const FastForwardCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fast-forward-circle-fill", "regular");
pub const FastForwardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fast-forward-fill", "regular");
pub const Feather: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "feather", "regular");
pub const Feather2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "feather2", "regular");
pub const File: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file", "regular");
pub const FileArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-arrow-down", "regular");
pub const FileArrowDownFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-arrow-down-fill", "regular");
pub const FileArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-arrow-up", "regular");
pub const FileArrowUpFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-arrow-up-fill", "regular");
pub const FileBarGraph: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-bar-graph", "regular");
pub const FileBarGraphFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-bar-graph-fill", "regular");
pub const FileBinary: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-binary", "regular");
pub const FileBinaryFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-binary-fill", "regular");
pub const FileBreak: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-break", "regular");
pub const FileBreakFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-break-fill", "regular");
pub const FileCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-check", "regular");
pub const FileCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-check-fill", "regular");
pub const FileCode: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-code", "regular");
pub const FileCodeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-code-fill", "regular");
pub const FileDiff: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-diff", "regular");
pub const FileDiffFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-diff-fill", "regular");
pub const FileEarmark: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark", "regular");
pub const FileEarmarkArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-arrow-down", "regular");
pub const FileEarmarkArrowDownFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-arrow-down-fill", "regular");
pub const FileEarmarkArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-arrow-up", "regular");
pub const FileEarmarkArrowUpFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-arrow-up-fill", "regular");
pub const FileEarmarkBarGraph: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-bar-graph", "regular");
pub const FileEarmarkBarGraphFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-bar-graph-fill", "regular");
pub const FileEarmarkBinary: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-binary", "regular");
pub const FileEarmarkBinaryFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-binary-fill", "regular");
pub const FileEarmarkBreak: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-break", "regular");
pub const FileEarmarkBreakFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-break-fill", "regular");
pub const FileEarmarkCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-check", "regular");
pub const FileEarmarkCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-check-fill", "regular");
pub const FileEarmarkCode: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-code", "regular");
pub const FileEarmarkCodeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-code-fill", "regular");
pub const FileEarmarkDiff: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-diff", "regular");
pub const FileEarmarkDiffFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-diff-fill", "regular");
pub const FileEarmarkEasel: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-easel", "regular");
pub const FileEarmarkEaselFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-easel-fill", "regular");
pub const FileEarmarkExcel: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-excel", "regular");
pub const FileEarmarkExcelFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-excel-fill", "regular");
pub const FileEarmarkFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-fill", "regular");
pub const FileEarmarkFont: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-font", "regular");
pub const FileEarmarkFontFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-font-fill", "regular");
pub const FileEarmarkImage: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-image", "regular");
pub const FileEarmarkImageFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-image-fill", "regular");
pub const FileEarmarkLock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-lock", "regular");
pub const FileEarmarkLockFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-lock-fill", "regular");
pub const FileEarmarkLock2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-lock2", "regular");
pub const FileEarmarkLock2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-lock2-fill", "regular");
pub const FileEarmarkMedical: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-medical", "regular");
pub const FileEarmarkMedicalFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-medical-fill", "regular");
pub const FileEarmarkMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-minus", "regular");
pub const FileEarmarkMinusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-minus-fill", "regular");
pub const FileEarmarkMusic: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-music", "regular");
pub const FileEarmarkMusicFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-music-fill", "regular");
pub const FileEarmarkPdf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-pdf", "regular");
pub const FileEarmarkPdfFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-pdf-fill", "regular");
pub const FileEarmarkPerson: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-person", "regular");
pub const FileEarmarkPersonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-person-fill", "regular");
pub const FileEarmarkPlay: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-play", "regular");
pub const FileEarmarkPlayFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-play-fill", "regular");
pub const FileEarmarkPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-plus", "regular");
pub const FileEarmarkPlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-plus-fill", "regular");
pub const FileEarmarkPost: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-post", "regular");
pub const FileEarmarkPostFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-post-fill", "regular");
pub const FileEarmarkPpt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-ppt", "regular");
pub const FileEarmarkPptFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-ppt-fill", "regular");
pub const FileEarmarkRichtext: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-richtext", "regular");
pub const FileEarmarkRichtextFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-richtext-fill", "regular");
pub const FileEarmarkRuled: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-ruled", "regular");
pub const FileEarmarkRuledFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-ruled-fill", "regular");
pub const FileEarmarkSlides: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-slides", "regular");
pub const FileEarmarkSlidesFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-slides-fill", "regular");
pub const FileEarmarkSpreadsheet: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-spreadsheet", "regular");
pub const FileEarmarkSpreadsheetFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-spreadsheet-fill", "regular");
pub const FileEarmarkText: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-text", "regular");
pub const FileEarmarkTextFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-text-fill", "regular");
pub const FileEarmarkWord: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-word", "regular");
pub const FileEarmarkWordFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-word-fill", "regular");
pub const FileEarmarkX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-x", "regular");
pub const FileEarmarkXFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-x-fill", "regular");
pub const FileEarmarkZip: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-zip", "regular");
pub const FileEarmarkZipFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-earmark-zip-fill", "regular");
pub const FileEasel: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-easel", "regular");
pub const FileEaselFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-easel-fill", "regular");
pub const FileExcel: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-excel", "regular");
pub const FileExcelFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-excel-fill", "regular");
pub const FileFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-fill", "regular");
pub const FileFont: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-font", "regular");
pub const FileFontFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-font-fill", "regular");
pub const FileImage: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-image", "regular");
pub const FileImageFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-image-fill", "regular");
pub const FileLock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-lock", "regular");
pub const FileLockFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-lock-fill", "regular");
pub const FileLock2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-lock2", "regular");
pub const FileLock2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-lock2-fill", "regular");
pub const FileMedical: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-medical", "regular");
pub const FileMedicalFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-medical-fill", "regular");
pub const FileMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-minus", "regular");
pub const FileMinusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-minus-fill", "regular");
pub const FileMusic: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-music", "regular");
pub const FileMusicFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-music-fill", "regular");
pub const FilePdf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-pdf", "regular");
pub const FilePdfFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-pdf-fill", "regular");
pub const FilePerson: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-person", "regular");
pub const FilePersonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-person-fill", "regular");
pub const FilePlay: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-play", "regular");
pub const FilePlayFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-play-fill", "regular");
pub const FilePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-plus", "regular");
pub const FilePlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-plus-fill", "regular");
pub const FilePost: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-post", "regular");
pub const FilePostFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-post-fill", "regular");
pub const FilePpt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-ppt", "regular");
pub const FilePptFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-ppt-fill", "regular");
pub const FileRichtext: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-richtext", "regular");
pub const FileRichtextFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-richtext-fill", "regular");
pub const FileRuled: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-ruled", "regular");
pub const FileRuledFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-ruled-fill", "regular");
pub const FileSlides: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-slides", "regular");
pub const FileSlidesFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-slides-fill", "regular");
pub const FileSpreadsheet: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-spreadsheet", "regular");
pub const FileSpreadsheetFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-spreadsheet-fill", "regular");
pub const FileText: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-text", "regular");
pub const FileTextFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-text-fill", "regular");
pub const FileWord: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-word", "regular");
pub const FileWordFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-word-fill", "regular");
pub const FileX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-x", "regular");
pub const FileXFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-x-fill", "regular");
pub const FileZip: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-zip", "regular");
pub const FileZipFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "file-zip-fill", "regular");
pub const Files: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "files", "regular");
pub const FilesAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "files-alt", "regular");
pub const FiletypeAac: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-aac", "regular");
pub const FiletypeAi: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-ai", "regular");
pub const FiletypeBmp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-bmp", "regular");
pub const FiletypeCs: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-cs", "regular");
pub const FiletypeCss: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-css", "regular");
pub const FiletypeCsv: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-csv", "regular");
pub const FiletypeDoc: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-doc", "regular");
pub const FiletypeDocx: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-docx", "regular");
pub const FiletypeExe: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-exe", "regular");
pub const FiletypeGif: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-gif", "regular");
pub const FiletypeHeic: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-heic", "regular");
pub const FiletypeHtml: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-html", "regular");
pub const FiletypeJava: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-java", "regular");
pub const FiletypeJpg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-jpg", "regular");
pub const FiletypeJs: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-js", "regular");
pub const FiletypeJson: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-json", "regular");
pub const FiletypeJsx: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-jsx", "regular");
pub const FiletypeKey: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-key", "regular");
pub const FiletypeM4p: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-m4p", "regular");
pub const FiletypeMd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-md", "regular");
pub const FiletypeMdx: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-mdx", "regular");
pub const FiletypeMov: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-mov", "regular");
pub const FiletypeMp3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-mp3", "regular");
pub const FiletypeMp4: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-mp4", "regular");
pub const FiletypeOtf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-otf", "regular");
pub const FiletypePdf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-pdf", "regular");
pub const FiletypePhp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-php", "regular");
pub const FiletypePng: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-png", "regular");
pub const FiletypePpt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-ppt", "regular");
pub const FiletypePptx: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-pptx", "regular");
pub const FiletypePsd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-psd", "regular");
pub const FiletypePy: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-py", "regular");
pub const FiletypeRaw: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-raw", "regular");
pub const FiletypeRb: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-rb", "regular");
pub const FiletypeSass: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-sass", "regular");
pub const FiletypeScss: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-scss", "regular");
pub const FiletypeSh: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-sh", "regular");
pub const FiletypeSql: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-sql", "regular");
pub const FiletypeSvg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-svg", "regular");
pub const FiletypeTiff: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-tiff", "regular");
pub const FiletypeTsx: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-tsx", "regular");
pub const FiletypeTtf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-ttf", "regular");
pub const FiletypeTxt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-txt", "regular");
pub const FiletypeWav: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-wav", "regular");
pub const FiletypeWoff: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-woff", "regular");
pub const FiletypeXls: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-xls", "regular");
pub const FiletypeXlsx: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-xlsx", "regular");
pub const FiletypeXml: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-xml", "regular");
pub const FiletypeYml: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filetype-yml", "regular");
pub const Film: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "film", "regular");
pub const Filter: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filter", "regular");
pub const FilterCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filter-circle", "regular");
pub const FilterCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filter-circle-fill", "regular");
pub const FilterLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filter-left", "regular");
pub const FilterRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filter-right", "regular");
pub const FilterSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filter-square", "regular");
pub const FilterSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "filter-square-fill", "regular");
pub const Fingerprint: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fingerprint", "regular");
pub const Fire: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fire", "regular");
pub const Flag: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "flag", "regular");
pub const FlagFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "flag-fill", "regular");
pub const Flask: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "flask", "regular");
pub const FlaskFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "flask-fill", "regular");
pub const FlaskFlorence: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "flask-florence", "regular");
pub const FlaskFlorenceFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "flask-florence-fill", "regular");
pub const Floppy: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "floppy", "regular");
pub const FloppyFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "floppy-fill", "regular");
pub const Floppy2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "floppy2", "regular");
pub const Floppy2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "floppy2-fill", "regular");
pub const Flower1: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "flower1", "regular");
pub const Flower2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "flower2", "regular");
pub const Flower3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "flower3", "regular");
pub const Folder: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "folder", "regular");
pub const FolderCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "folder-check", "regular");
pub const FolderFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "folder-fill", "regular");
pub const FolderMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "folder-minus", "regular");
pub const FolderPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "folder-plus", "regular");
pub const FolderSymlink: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "folder-symlink", "regular");
pub const FolderSymlinkFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "folder-symlink-fill", "regular");
pub const FolderX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "folder-x", "regular");
pub const Folder2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "folder2", "regular");
pub const Folder2Open: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "folder2-open", "regular");
pub const Fonts: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fonts", "regular");
pub const ForkKnife: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fork-knife", "regular");
pub const Forward: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "forward", "regular");
pub const ForwardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "forward-fill", "regular");
pub const Front: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "front", "regular");
pub const FuelPump: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fuel-pump", "regular");
pub const FuelPumpDiesel: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fuel-pump-diesel", "regular");
pub const FuelPumpDieselFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fuel-pump-diesel-fill", "regular");
pub const FuelPumpFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fuel-pump-fill", "regular");
pub const Fullscreen: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fullscreen", "regular");
pub const FullscreenExit: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "fullscreen-exit", "regular");
pub const Funnel: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "funnel", "regular");
pub const FunnelFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "funnel-fill", "regular");
pub const Gear: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gear", "regular");
pub const GearFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gear-fill", "regular");
pub const GearWide: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gear-wide", "regular");
pub const GearWideConnected: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gear-wide-connected", "regular");
pub const Gem: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gem", "regular");
pub const GenderAmbiguous: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gender-ambiguous", "regular");
pub const GenderFemale: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gender-female", "regular");
pub const GenderMale: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gender-male", "regular");
pub const GenderNeuter: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gender-neuter", "regular");
pub const GenderTrans: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gender-trans", "regular");
pub const Geo: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "geo", "regular");
pub const GeoAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "geo-alt", "regular");
pub const GeoAltFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "geo-alt-fill", "regular");
pub const GeoFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "geo-fill", "regular");
pub const Gift: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gift", "regular");
pub const GiftFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gift-fill", "regular");
pub const Git: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "git", "regular");
pub const Github: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "github", "regular");
pub const Gitlab: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gitlab", "regular");
pub const Globe: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "globe", "regular");
pub const GlobeAmericas: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "globe-americas", "regular");
pub const GlobeAmericasFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "globe-americas-fill", "regular");
pub const GlobeAsiaAustralia: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "globe-asia-australia", "regular");
pub const GlobeAsiaAustraliaFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "globe-asia-australia-fill", "regular");
pub const GlobeCentralSouthAsia: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "globe-central-south-asia", "regular");
pub const GlobeCentralSouthAsiaFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "globe-central-south-asia-fill", "regular");
pub const GlobeEuropeAfrica: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "globe-europe-africa", "regular");
pub const GlobeEuropeAfricaFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "globe-europe-africa-fill", "regular");
pub const Globe2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "globe2", "regular");
pub const Google: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "google", "regular");
pub const GooglePlay: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "google-play", "regular");
pub const GpuCard: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "gpu-card", "regular");
pub const GraphDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "graph-down", "regular");
pub const GraphDownArrow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "graph-down-arrow", "regular");
pub const GraphUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "graph-up", "regular");
pub const GraphUpArrow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "graph-up-arrow", "regular");
pub const Grid: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "grid", "regular");
pub const Grid1x2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "grid-1x2", "regular");
pub const Grid1x2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "grid-1x2-fill", "regular");
pub const Grid3x2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "grid-3x2", "regular");
pub const Grid3x2Gap: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "grid-3x2-gap", "regular");
pub const Grid3x2GapFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "grid-3x2-gap-fill", "regular");
pub const Grid3x3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "grid-3x3", "regular");
pub const Grid3x3Gap: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "grid-3x3-gap", "regular");
pub const Grid3x3GapFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "grid-3x3-gap-fill", "regular");
pub const GridFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "grid-fill", "regular");
pub const GripHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "grip-horizontal", "regular");
pub const GripVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "grip-vertical", "regular");
pub const HCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "h-circle", "regular");
pub const HCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "h-circle-fill", "regular");
pub const HSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "h-square", "regular");
pub const HSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "h-square-fill", "regular");
pub const Hammer: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hammer", "regular");
pub const HandIndex: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hand-index", "regular");
pub const HandIndexFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hand-index-fill", "regular");
pub const HandIndexThumb: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hand-index-thumb", "regular");
pub const HandIndexThumbFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hand-index-thumb-fill", "regular");
pub const HandThumbsDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hand-thumbs-down", "regular");
pub const HandThumbsDownFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hand-thumbs-down-fill", "regular");
pub const HandThumbsUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hand-thumbs-up", "regular");
pub const HandThumbsUpFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hand-thumbs-up-fill", "regular");
pub const Handbag: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "handbag", "regular");
pub const HandbagFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "handbag-fill", "regular");
pub const Hash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hash", "regular");
pub const Hdd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hdd", "regular");
pub const HddFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hdd-fill", "regular");
pub const HddNetwork: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hdd-network", "regular");
pub const HddNetworkFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hdd-network-fill", "regular");
pub const HddRack: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hdd-rack", "regular");
pub const HddRackFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hdd-rack-fill", "regular");
pub const HddStack: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hdd-stack", "regular");
pub const HddStackFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hdd-stack-fill", "regular");
pub const Hdmi: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hdmi", "regular");
pub const HdmiFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hdmi-fill", "regular");
pub const Headphones: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "headphones", "regular");
pub const Headset: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "headset", "regular");
pub const HeadsetVr: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "headset-vr", "regular");
pub const Heart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "heart", "regular");
pub const HeartArrow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "heart-arrow", "regular");
pub const HeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "heart-fill", "regular");
pub const HeartHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "heart-half", "regular");
pub const HeartPulse: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "heart-pulse", "regular");
pub const HeartPulseFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "heart-pulse-fill", "regular");
pub const Heartbreak: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "heartbreak", "regular");
pub const HeartbreakFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "heartbreak-fill", "regular");
pub const Hearts: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hearts", "regular");
pub const Heptagon: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "heptagon", "regular");
pub const HeptagonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "heptagon-fill", "regular");
pub const HeptagonHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "heptagon-half", "regular");
pub const Hexagon: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hexagon", "regular");
pub const HexagonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hexagon-fill", "regular");
pub const HexagonHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hexagon-half", "regular");
pub const Highlighter: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "highlighter", "regular");
pub const Highlights: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "highlights", "regular");
pub const Hospital: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hospital", "regular");
pub const HospitalFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hospital-fill", "regular");
pub const Hourglass: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hourglass", "regular");
pub const HourglassBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hourglass-bottom", "regular");
pub const HourglassSplit: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hourglass-split", "regular");
pub const HourglassTop: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hourglass-top", "regular");
pub const House: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house", "regular");
pub const HouseAdd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-add", "regular");
pub const HouseAddFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-add-fill", "regular");
pub const HouseCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-check", "regular");
pub const HouseCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-check-fill", "regular");
pub const HouseDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-dash", "regular");
pub const HouseDashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-dash-fill", "regular");
pub const HouseDoor: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-door", "regular");
pub const HouseDoorFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-door-fill", "regular");
pub const HouseDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-down", "regular");
pub const HouseDownFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-down-fill", "regular");
pub const HouseExclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-exclamation", "regular");
pub const HouseExclamationFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-exclamation-fill", "regular");
pub const HouseFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-fill", "regular");
pub const HouseGear: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-gear", "regular");
pub const HouseGearFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-gear-fill", "regular");
pub const HouseHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-heart", "regular");
pub const HouseHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-heart-fill", "regular");
pub const HouseLock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-lock", "regular");
pub const HouseLockFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-lock-fill", "regular");
pub const HouseSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-slash", "regular");
pub const HouseSlashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-slash-fill", "regular");
pub const HouseUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-up", "regular");
pub const HouseUpFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-up-fill", "regular");
pub const HouseX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-x", "regular");
pub const HouseXFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "house-x-fill", "regular");
pub const Houses: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "houses", "regular");
pub const HousesFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "houses-fill", "regular");
pub const Hr: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hr", "regular");
pub const Hurricane: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hurricane", "regular");
pub const Hypnotize: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "hypnotize", "regular");
pub const Image: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "image", "regular");
pub const ImageAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "image-alt", "regular");
pub const ImageFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "image-fill", "regular");
pub const Images: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "images", "regular");
pub const Inbox: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "inbox", "regular");
pub const InboxFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "inbox-fill", "regular");
pub const Inboxes: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "inboxes", "regular");
pub const InboxesFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "inboxes-fill", "regular");
pub const Incognito: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "incognito", "regular");
pub const Indent: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "indent", "regular");
pub const Infinity: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "infinity", "regular");
pub const Info: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "info", "regular");
pub const InfoCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "info-circle", "regular");
pub const InfoCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "info-circle-fill", "regular");
pub const InfoLg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "info-lg", "regular");
pub const InfoSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "info-square", "regular");
pub const InfoSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "info-square-fill", "regular");
pub const InputCursor: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "input-cursor", "regular");
pub const InputCursorText: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "input-cursor-text", "regular");
pub const Instagram: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "instagram", "regular");
pub const Intersect: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "intersect", "regular");
pub const Javascript: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "javascript", "regular");
pub const Journal: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal", "regular");
pub const JournalAlbum: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-album", "regular");
pub const JournalArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-arrow-down", "regular");
pub const JournalArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-arrow-up", "regular");
pub const JournalBookmark: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-bookmark", "regular");
pub const JournalBookmarkFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-bookmark-fill", "regular");
pub const JournalCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-check", "regular");
pub const JournalCode: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-code", "regular");
pub const JournalMedical: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-medical", "regular");
pub const JournalMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-minus", "regular");
pub const JournalPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-plus", "regular");
pub const JournalRichtext: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-richtext", "regular");
pub const JournalText: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-text", "regular");
pub const JournalX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journal-x", "regular");
pub const Journals: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "journals", "regular");
pub const Joystick: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "joystick", "regular");
pub const Justify: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "justify", "regular");
pub const JustifyLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "justify-left", "regular");
pub const JustifyRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "justify-right", "regular");
pub const Kanban: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "kanban", "regular");
pub const KanbanFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "kanban-fill", "regular");
pub const Key: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "key", "regular");
pub const KeyFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "key-fill", "regular");
pub const Keyboard: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "keyboard", "regular");
pub const KeyboardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "keyboard-fill", "regular");
pub const Ladder: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ladder", "regular");
pub const Lamp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lamp", "regular");
pub const LampFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lamp-fill", "regular");
pub const Laptop: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "laptop", "regular");
pub const LaptopFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "laptop-fill", "regular");
pub const LayerBackward: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layer-backward", "regular");
pub const LayerForward: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layer-forward", "regular");
pub const Layers: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layers", "regular");
pub const LayersFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layers-fill", "regular");
pub const LayersHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layers-half", "regular");
pub const LayoutSidebar: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layout-sidebar", "regular");
pub const LayoutSidebarInset: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layout-sidebar-inset", "regular");
pub const LayoutSidebarInsetReverse: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layout-sidebar-inset-reverse", "regular");
pub const LayoutSidebarReverse: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layout-sidebar-reverse", "regular");
pub const LayoutSplit: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layout-split", "regular");
pub const LayoutTextSidebar: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layout-text-sidebar", "regular");
pub const LayoutTextSidebarReverse: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layout-text-sidebar-reverse", "regular");
pub const LayoutTextWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layout-text-window", "regular");
pub const LayoutTextWindowReverse: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layout-text-window-reverse", "regular");
pub const LayoutThreeColumns: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layout-three-columns", "regular");
pub const LayoutWtf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "layout-wtf", "regular");
pub const Leaf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "leaf", "regular");
pub const LeafFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "leaf-fill", "regular");
pub const LifePreserver: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "life-preserver", "regular");
pub const Lightbulb: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lightbulb", "regular");
pub const LightbulbFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lightbulb-fill", "regular");
pub const LightbulbOff: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lightbulb-off", "regular");
pub const LightbulbOffFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lightbulb-off-fill", "regular");
pub const Lightning: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lightning", "regular");
pub const LightningCharge: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lightning-charge", "regular");
pub const LightningChargeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lightning-charge-fill", "regular");
pub const LightningFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lightning-fill", "regular");
pub const Line: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "line", "regular");
pub const Link: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "link", "regular");
pub const Link45deg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "link-45deg", "regular");
pub const Linkedin: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "linkedin", "regular");
pub const List: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "list", "regular");
pub const ListCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "list-check", "regular");
pub const ListColumns: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "list-columns", "regular");
pub const ListColumnsReverse: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "list-columns-reverse", "regular");
pub const ListNested: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "list-nested", "regular");
pub const ListOl: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "list-ol", "regular");
pub const ListStars: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "list-stars", "regular");
pub const ListTask: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "list-task", "regular");
pub const ListUl: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "list-ul", "regular");
pub const Lock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lock", "regular");
pub const LockFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lock-fill", "regular");
pub const Luggage: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "luggage", "regular");
pub const LuggageFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "luggage-fill", "regular");
pub const Lungs: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lungs", "regular");
pub const LungsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "lungs-fill", "regular");
pub const Magic: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "magic", "regular");
pub const Magnet: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "magnet", "regular");
pub const MagnetFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "magnet-fill", "regular");
pub const Mailbox: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mailbox", "regular");
pub const MailboxFlag: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mailbox-flag", "regular");
pub const Mailbox2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mailbox2", "regular");
pub const Mailbox2Flag: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mailbox2-flag", "regular");
pub const Map: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "map", "regular");
pub const MapFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "map-fill", "regular");
pub const Markdown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "markdown", "regular");
pub const MarkdownFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "markdown-fill", "regular");
pub const MarkerTip: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "marker-tip", "regular");
pub const Mask: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mask", "regular");
pub const Mastodon: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mastodon", "regular");
pub const MeasuringCup: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "measuring-cup", "regular");
pub const MeasuringCupFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "measuring-cup-fill", "regular");
pub const Medium: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "medium", "regular");
pub const Megaphone: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "megaphone", "regular");
pub const MegaphoneFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "megaphone-fill", "regular");
pub const Memory: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "memory", "regular");
pub const MenuApp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "menu-app", "regular");
pub const MenuAppFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "menu-app-fill", "regular");
pub const MenuButton: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "menu-button", "regular");
pub const MenuButtonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "menu-button-fill", "regular");
pub const MenuButtonWide: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "menu-button-wide", "regular");
pub const MenuButtonWideFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "menu-button-wide-fill", "regular");
pub const MenuDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "menu-down", "regular");
pub const MenuUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "menu-up", "regular");
pub const Messenger: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "messenger", "regular");
pub const Meta: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "meta", "regular");
pub const Mic: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mic", "regular");
pub const MicFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mic-fill", "regular");
pub const MicMute: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mic-mute", "regular");
pub const MicMuteFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mic-mute-fill", "regular");
pub const Microsoft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "microsoft", "regular");
pub const MicrosoftTeams: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "microsoft-teams", "regular");
pub const Minecart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "minecart", "regular");
pub const MinecartLoaded: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "minecart-loaded", "regular");
pub const Modem: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "modem", "regular");
pub const ModemFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "modem-fill", "regular");
pub const Moisture: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "moisture", "regular");
pub const Moon: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "moon", "regular");
pub const MoonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "moon-fill", "regular");
pub const MoonStars: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "moon-stars", "regular");
pub const MoonStarsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "moon-stars-fill", "regular");
pub const Mortarboard: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mortarboard", "regular");
pub const MortarboardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mortarboard-fill", "regular");
pub const Motherboard: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "motherboard", "regular");
pub const MotherboardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "motherboard-fill", "regular");
pub const Mouse: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mouse", "regular");
pub const MouseFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mouse-fill", "regular");
pub const Mouse2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mouse2", "regular");
pub const Mouse2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mouse2-fill", "regular");
pub const Mouse3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mouse3", "regular");
pub const Mouse3Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "mouse3-fill", "regular");
pub const MusicNote: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "music-note", "regular");
pub const MusicNoteBeamed: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "music-note-beamed", "regular");
pub const MusicNoteList: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "music-note-list", "regular");
pub const MusicPlayer: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "music-player", "regular");
pub const MusicPlayerFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "music-player-fill", "regular");
pub const Newspaper: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "newspaper", "regular");
pub const NintendoSwitch: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "nintendo-switch", "regular");
pub const NodeMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "node-minus", "regular");
pub const NodeMinusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "node-minus-fill", "regular");
pub const NodePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "node-plus", "regular");
pub const NodePlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "node-plus-fill", "regular");
pub const NoiseReduction: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "noise-reduction", "regular");
pub const Nut: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "nut", "regular");
pub const NutFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "nut-fill", "regular");
pub const Nvidia: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "nvidia", "regular");
pub const Nvme: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "nvme", "regular");
pub const NvmeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "nvme-fill", "regular");
pub const Octagon: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "octagon", "regular");
pub const OctagonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "octagon-fill", "regular");
pub const OctagonHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "octagon-half", "regular");
pub const Openai: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "openai", "regular");
pub const Opencollective: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "opencollective", "regular");
pub const OpticalAudio: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "optical-audio", "regular");
pub const OpticalAudioFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "optical-audio-fill", "regular");
pub const Option: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "option", "regular");
pub const Outlet: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "outlet", "regular");
pub const PCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "p-circle", "regular");
pub const PCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "p-circle-fill", "regular");
pub const PSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "p-square", "regular");
pub const PSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "p-square-fill", "regular");
pub const PaintBucket: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "paint-bucket", "regular");
pub const Palette: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "palette", "regular");
pub const PaletteFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "palette-fill", "regular");
pub const Palette2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "palette2", "regular");
pub const Paperclip: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "paperclip", "regular");
pub const Paragraph: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "paragraph", "regular");
pub const Pass: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pass", "regular");
pub const PassFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pass-fill", "regular");
pub const Passport: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "passport", "regular");
pub const PassportFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "passport-fill", "regular");
pub const PatchCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "patch-check", "regular");
pub const PatchCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "patch-check-fill", "regular");
pub const PatchExclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "patch-exclamation", "regular");
pub const PatchExclamationFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "patch-exclamation-fill", "regular");
pub const PatchMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "patch-minus", "regular");
pub const PatchMinusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "patch-minus-fill", "regular");
pub const PatchPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "patch-plus", "regular");
pub const PatchPlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "patch-plus-fill", "regular");
pub const PatchQuestion: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "patch-question", "regular");
pub const PatchQuestionFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "patch-question-fill", "regular");
pub const Pause: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pause", "regular");
pub const PauseBtn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pause-btn", "regular");
pub const PauseBtnFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pause-btn-fill", "regular");
pub const PauseCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pause-circle", "regular");
pub const PauseCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pause-circle-fill", "regular");
pub const PauseFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pause-fill", "regular");
pub const Paypal: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "paypal", "regular");
pub const Pc: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pc", "regular");
pub const PcDisplay: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pc-display", "regular");
pub const PcDisplayHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pc-display-horizontal", "regular");
pub const PcHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pc-horizontal", "regular");
pub const PciCard: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pci-card", "regular");
pub const PciCardNetwork: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pci-card-network", "regular");
pub const PciCardSound: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pci-card-sound", "regular");
pub const Peace: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "peace", "regular");
pub const PeaceFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "peace-fill", "regular");
pub const Pen: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pen", "regular");
pub const PenFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pen-fill", "regular");
pub const Pencil: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pencil", "regular");
pub const PencilFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pencil-fill", "regular");
pub const PencilSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pencil-square", "regular");
pub const Pentagon: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pentagon", "regular");
pub const PentagonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pentagon-fill", "regular");
pub const PentagonHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pentagon-half", "regular");
pub const People: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "people", "regular");
pub const PeopleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "people-fill", "regular");
pub const Percent: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "percent", "regular");
pub const Perplexity: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "perplexity", "regular");
pub const Person: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person", "regular");
pub const PersonAdd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-add", "regular");
pub const PersonArmsUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-arms-up", "regular");
pub const PersonBadge: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-badge", "regular");
pub const PersonBadgeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-badge-fill", "regular");
pub const PersonBoundingBox: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-bounding-box", "regular");
pub const PersonCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-check", "regular");
pub const PersonCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-check-fill", "regular");
pub const PersonCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-circle", "regular");
pub const PersonDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-dash", "regular");
pub const PersonDashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-dash-fill", "regular");
pub const PersonDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-down", "regular");
pub const PersonExclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-exclamation", "regular");
pub const PersonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-fill", "regular");
pub const PersonFillAdd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-fill-add", "regular");
pub const PersonFillCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-fill-check", "regular");
pub const PersonFillDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-fill-dash", "regular");
pub const PersonFillDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-fill-down", "regular");
pub const PersonFillExclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-fill-exclamation", "regular");
pub const PersonFillGear: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-fill-gear", "regular");
pub const PersonFillLock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-fill-lock", "regular");
pub const PersonFillSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-fill-slash", "regular");
pub const PersonFillUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-fill-up", "regular");
pub const PersonFillX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-fill-x", "regular");
pub const PersonGear: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-gear", "regular");
pub const PersonHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-heart", "regular");
pub const PersonHearts: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-hearts", "regular");
pub const PersonLinesFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-lines-fill", "regular");
pub const PersonLock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-lock", "regular");
pub const PersonPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-plus", "regular");
pub const PersonPlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-plus-fill", "regular");
pub const PersonRaisedHand: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-raised-hand", "regular");
pub const PersonRolodex: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-rolodex", "regular");
pub const PersonSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-slash", "regular");
pub const PersonSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-square", "regular");
pub const PersonStanding: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-standing", "regular");
pub const PersonStandingDress: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-standing-dress", "regular");
pub const PersonUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-up", "regular");
pub const PersonVcard: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-vcard", "regular");
pub const PersonVcardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-vcard-fill", "regular");
pub const PersonVideo: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-video", "regular");
pub const PersonVideo2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-video2", "regular");
pub const PersonVideo3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-video3", "regular");
pub const PersonWalking: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-walking", "regular");
pub const PersonWheelchair: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-wheelchair", "regular");
pub const PersonWorkspace: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-workspace", "regular");
pub const PersonX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-x", "regular");
pub const PersonXFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "person-x-fill", "regular");
pub const Phone: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "phone", "regular");
pub const PhoneFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "phone-fill", "regular");
pub const PhoneFlip: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "phone-flip", "regular");
pub const PhoneLandscape: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "phone-landscape", "regular");
pub const PhoneLandscapeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "phone-landscape-fill", "regular");
pub const PhoneVibrate: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "phone-vibrate", "regular");
pub const PhoneVibrateFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "phone-vibrate-fill", "regular");
pub const PieChart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pie-chart", "regular");
pub const PieChartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pie-chart-fill", "regular");
pub const PiggyBank: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "piggy-bank", "regular");
pub const PiggyBankFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "piggy-bank-fill", "regular");
pub const Pin: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pin", "regular");
pub const PinAngle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pin-angle", "regular");
pub const PinAngleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pin-angle-fill", "regular");
pub const PinFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pin-fill", "regular");
pub const PinMap: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pin-map", "regular");
pub const PinMapFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pin-map-fill", "regular");
pub const Pinterest: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pinterest", "regular");
pub const Pip: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pip", "regular");
pub const PipFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "pip-fill", "regular");
pub const Play: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "play", "regular");
pub const PlayBtn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "play-btn", "regular");
pub const PlayBtnFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "play-btn-fill", "regular");
pub const PlayCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "play-circle", "regular");
pub const PlayCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "play-circle-fill", "regular");
pub const PlayFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "play-fill", "regular");
pub const Playstation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "playstation", "regular");
pub const Plug: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "plug", "regular");
pub const PlugFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "plug-fill", "regular");
pub const Plugin: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "plugin", "regular");
pub const Plus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "plus", "regular");
pub const PlusCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "plus-circle", "regular");
pub const PlusCircleDotted: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "plus-circle-dotted", "regular");
pub const PlusCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "plus-circle-fill", "regular");
pub const PlusLg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "plus-lg", "regular");
pub const PlusSlashMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "plus-slash-minus", "regular");
pub const PlusSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "plus-square", "regular");
pub const PlusSquareDotted: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "plus-square-dotted", "regular");
pub const PlusSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "plus-square-fill", "regular");
pub const Postage: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "postage", "regular");
pub const PostageFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "postage-fill", "regular");
pub const PostageHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "postage-heart", "regular");
pub const PostageHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "postage-heart-fill", "regular");
pub const Postcard: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "postcard", "regular");
pub const PostcardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "postcard-fill", "regular");
pub const PostcardHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "postcard-heart", "regular");
pub const PostcardHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "postcard-heart-fill", "regular");
pub const Power: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "power", "regular");
pub const Prescription: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "prescription", "regular");
pub const Prescription2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "prescription2", "regular");
pub const Printer: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "printer", "regular");
pub const PrinterFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "printer-fill", "regular");
pub const Projector: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "projector", "regular");
pub const ProjectorFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "projector-fill", "regular");
pub const Puzzle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "puzzle", "regular");
pub const PuzzleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "puzzle-fill", "regular");
pub const QrCode: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "qr-code", "regular");
pub const QrCodeScan: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "qr-code-scan", "regular");
pub const Question: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "question", "regular");
pub const QuestionCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "question-circle", "regular");
pub const QuestionCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "question-circle-fill", "regular");
pub const QuestionDiamond: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "question-diamond", "regular");
pub const QuestionDiamondFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "question-diamond-fill", "regular");
pub const QuestionLg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "question-lg", "regular");
pub const QuestionOctagon: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "question-octagon", "regular");
pub const QuestionOctagonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "question-octagon-fill", "regular");
pub const QuestionSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "question-square", "regular");
pub const QuestionSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "question-square-fill", "regular");
pub const Quora: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "quora", "regular");
pub const Quote: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "quote", "regular");
pub const RCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "r-circle", "regular");
pub const RCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "r-circle-fill", "regular");
pub const RSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "r-square", "regular");
pub const RSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "r-square-fill", "regular");
pub const Radar: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "radar", "regular");
pub const Radioactive: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "radioactive", "regular");
pub const Rainbow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rainbow", "regular");
pub const Receipt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "receipt", "regular");
pub const ReceiptCutoff: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "receipt-cutoff", "regular");
pub const Reception0: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "reception-0", "regular");
pub const Reception1: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "reception-1", "regular");
pub const Reception2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "reception-2", "regular");
pub const Reception3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "reception-3", "regular");
pub const Reception4: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "reception-4", "regular");
pub const Record: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "record", "regular");
pub const RecordBtn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "record-btn", "regular");
pub const RecordBtnFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "record-btn-fill", "regular");
pub const RecordCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "record-circle", "regular");
pub const RecordCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "record-circle-fill", "regular");
pub const RecordFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "record-fill", "regular");
pub const Record2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "record2", "regular");
pub const Record2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "record2-fill", "regular");
pub const Recycle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "recycle", "regular");
pub const Reddit: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "reddit", "regular");
pub const Regex: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "regex", "regular");
pub const Repeat: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "repeat", "regular");
pub const Repeat1: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "repeat-1", "regular");
pub const Reply: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "reply", "regular");
pub const ReplyAll: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "reply-all", "regular");
pub const ReplyAllFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "reply-all-fill", "regular");
pub const ReplyFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "reply-fill", "regular");
pub const Rewind: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rewind", "regular");
pub const RewindBtn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rewind-btn", "regular");
pub const RewindBtnFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rewind-btn-fill", "regular");
pub const RewindCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rewind-circle", "regular");
pub const RewindCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rewind-circle-fill", "regular");
pub const RewindFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rewind-fill", "regular");
pub const Robot: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "robot", "regular");
pub const Rocket: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rocket", "regular");
pub const RocketFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rocket-fill", "regular");
pub const RocketTakeoff: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rocket-takeoff", "regular");
pub const RocketTakeoffFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rocket-takeoff-fill", "regular");
pub const Router: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "router", "regular");
pub const RouterFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "router-fill", "regular");
pub const Rss: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rss", "regular");
pub const RssFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rss-fill", "regular");
pub const Rulers: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "rulers", "regular");
pub const Safe: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "safe", "regular");
pub const SafeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "safe-fill", "regular");
pub const Safe2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "safe2", "regular");
pub const Safe2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "safe2-fill", "regular");
pub const Save: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "save", "regular");
pub const SaveFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "save-fill", "regular");
pub const Save2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "save2", "regular");
pub const Save2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "save2-fill", "regular");
pub const Scissors: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "scissors", "regular");
pub const Scooter: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "scooter", "regular");
pub const Screwdriver: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "screwdriver", "regular");
pub const SdCard: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sd-card", "regular");
pub const SdCardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sd-card-fill", "regular");
pub const Search: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "search", "regular");
pub const SearchHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "search-heart", "regular");
pub const SearchHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "search-heart-fill", "regular");
pub const SegmentedNav: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "segmented-nav", "regular");
pub const Send: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send", "regular");
pub const SendArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-arrow-down", "regular");
pub const SendArrowDownFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-arrow-down-fill", "regular");
pub const SendArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-arrow-up", "regular");
pub const SendArrowUpFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-arrow-up-fill", "regular");
pub const SendCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-check", "regular");
pub const SendCheckFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-check-fill", "regular");
pub const SendDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-dash", "regular");
pub const SendDashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-dash-fill", "regular");
pub const SendExclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-exclamation", "regular");
pub const SendExclamationFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-exclamation-fill", "regular");
pub const SendFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-fill", "regular");
pub const SendPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-plus", "regular");
pub const SendPlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-plus-fill", "regular");
pub const SendSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-slash", "regular");
pub const SendSlashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-slash-fill", "regular");
pub const SendX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-x", "regular");
pub const SendXFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "send-x-fill", "regular");
pub const Server: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "server", "regular");
pub const Shadows: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shadows", "regular");
pub const Share: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "share", "regular");
pub const ShareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "share-fill", "regular");
pub const Shield: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield", "regular");
pub const ShieldCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-check", "regular");
pub const ShieldExclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-exclamation", "regular");
pub const ShieldFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-fill", "regular");
pub const ShieldFillCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-fill-check", "regular");
pub const ShieldFillExclamation: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-fill-exclamation", "regular");
pub const ShieldFillMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-fill-minus", "regular");
pub const ShieldFillPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-fill-plus", "regular");
pub const ShieldFillX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-fill-x", "regular");
pub const ShieldLock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-lock", "regular");
pub const ShieldLockFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-lock-fill", "regular");
pub const ShieldMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-minus", "regular");
pub const ShieldPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-plus", "regular");
pub const ShieldShaded: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-shaded", "regular");
pub const ShieldSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-slash", "regular");
pub const ShieldSlashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-slash-fill", "regular");
pub const ShieldX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shield-x", "regular");
pub const Shift: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shift", "regular");
pub const ShiftFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shift-fill", "regular");
pub const Shop: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shop", "regular");
pub const ShopWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shop-window", "regular");
pub const Shuffle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "shuffle", "regular");
pub const SignDeadEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-dead-end", "regular");
pub const SignDeadEndFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-dead-end-fill", "regular");
pub const SignDoNotEnter: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-do-not-enter", "regular");
pub const SignDoNotEnterFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-do-not-enter-fill", "regular");
pub const SignIntersection: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-intersection", "regular");
pub const SignIntersectionFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-intersection-fill", "regular");
pub const SignIntersectionSide: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-intersection-side", "regular");
pub const SignIntersectionSideFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-intersection-side-fill", "regular");
pub const SignIntersectionT: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-intersection-t", "regular");
pub const SignIntersectionTFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-intersection-t-fill", "regular");
pub const SignIntersectionY: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-intersection-y", "regular");
pub const SignIntersectionYFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-intersection-y-fill", "regular");
pub const SignMergeLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-merge-left", "regular");
pub const SignMergeLeftFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-merge-left-fill", "regular");
pub const SignMergeRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-merge-right", "regular");
pub const SignMergeRightFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-merge-right-fill", "regular");
pub const SignNoLeftTurn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-no-left-turn", "regular");
pub const SignNoLeftTurnFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-no-left-turn-fill", "regular");
pub const SignNoParking: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-no-parking", "regular");
pub const SignNoParkingFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-no-parking-fill", "regular");
pub const SignNoRightTurn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-no-right-turn", "regular");
pub const SignNoRightTurnFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-no-right-turn-fill", "regular");
pub const SignRailroad: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-railroad", "regular");
pub const SignRailroadFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-railroad-fill", "regular");
pub const SignStop: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-stop", "regular");
pub const SignStopFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-stop-fill", "regular");
pub const SignStopLights: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-stop-lights", "regular");
pub const SignStopLightsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-stop-lights-fill", "regular");
pub const SignTurnLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-turn-left", "regular");
pub const SignTurnLeftFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-turn-left-fill", "regular");
pub const SignTurnRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-turn-right", "regular");
pub const SignTurnRightFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-turn-right-fill", "regular");
pub const SignTurnSlightLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-turn-slight-left", "regular");
pub const SignTurnSlightLeftFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-turn-slight-left-fill", "regular");
pub const SignTurnSlightRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-turn-slight-right", "regular");
pub const SignTurnSlightRightFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-turn-slight-right-fill", "regular");
pub const SignYield: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-yield", "regular");
pub const SignYieldFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sign-yield-fill", "regular");
pub const Signal: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "signal", "regular");
pub const Signpost: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "signpost", "regular");
pub const Signpost2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "signpost-2", "regular");
pub const Signpost2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "signpost-2-fill", "regular");
pub const SignpostFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "signpost-fill", "regular");
pub const SignpostSplit: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "signpost-split", "regular");
pub const SignpostSplitFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "signpost-split-fill", "regular");
pub const Sim: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sim", "regular");
pub const SimFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sim-fill", "regular");
pub const SimSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sim-slash", "regular");
pub const SimSlashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sim-slash-fill", "regular");
pub const SinaWeibo: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sina-weibo", "regular");
pub const SkipBackward: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-backward", "regular");
pub const SkipBackwardBtn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-backward-btn", "regular");
pub const SkipBackwardBtnFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-backward-btn-fill", "regular");
pub const SkipBackwardCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-backward-circle", "regular");
pub const SkipBackwardCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-backward-circle-fill", "regular");
pub const SkipBackwardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-backward-fill", "regular");
pub const SkipEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-end", "regular");
pub const SkipEndBtn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-end-btn", "regular");
pub const SkipEndBtnFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-end-btn-fill", "regular");
pub const SkipEndCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-end-circle", "regular");
pub const SkipEndCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-end-circle-fill", "regular");
pub const SkipEndFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-end-fill", "regular");
pub const SkipForward: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-forward", "regular");
pub const SkipForwardBtn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-forward-btn", "regular");
pub const SkipForwardBtnFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-forward-btn-fill", "regular");
pub const SkipForwardCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-forward-circle", "regular");
pub const SkipForwardCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-forward-circle-fill", "regular");
pub const SkipForwardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-forward-fill", "regular");
pub const SkipStart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-start", "regular");
pub const SkipStartBtn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-start-btn", "regular");
pub const SkipStartBtnFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-start-btn-fill", "regular");
pub const SkipStartCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-start-circle", "regular");
pub const SkipStartCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-start-circle-fill", "regular");
pub const SkipStartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skip-start-fill", "regular");
pub const Skype: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "skype", "regular");
pub const Slack: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "slack", "regular");
pub const Slash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "slash", "regular");
pub const SlashCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "slash-circle", "regular");
pub const SlashCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "slash-circle-fill", "regular");
pub const SlashLg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "slash-lg", "regular");
pub const SlashSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "slash-square", "regular");
pub const SlashSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "slash-square-fill", "regular");
pub const Sliders: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sliders", "regular");
pub const Sliders2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sliders2", "regular");
pub const Sliders2Vertical: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sliders2-vertical", "regular");
pub const Smartwatch: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "smartwatch", "regular");
pub const Snapchat: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "snapchat", "regular");
pub const Snow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "snow", "regular");
pub const Snow2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "snow2", "regular");
pub const Snow3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "snow3", "regular");
pub const SortAlphaDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sort-alpha-down", "regular");
pub const SortAlphaDownAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sort-alpha-down-alt", "regular");
pub const SortAlphaUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sort-alpha-up", "regular");
pub const SortAlphaUpAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sort-alpha-up-alt", "regular");
pub const SortDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sort-down", "regular");
pub const SortDownAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sort-down-alt", "regular");
pub const SortNumericDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sort-numeric-down", "regular");
pub const SortNumericDownAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sort-numeric-down-alt", "regular");
pub const SortNumericUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sort-numeric-up", "regular");
pub const SortNumericUpAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sort-numeric-up-alt", "regular");
pub const SortUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sort-up", "regular");
pub const SortUpAlt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sort-up-alt", "regular");
pub const Soundwave: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "soundwave", "regular");
pub const Sourceforge: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sourceforge", "regular");
pub const Speaker: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "speaker", "regular");
pub const SpeakerFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "speaker-fill", "regular");
pub const Speedometer: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "speedometer", "regular");
pub const Speedometer2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "speedometer2", "regular");
pub const Spellcheck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "spellcheck", "regular");
pub const Spotify: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "spotify", "regular");
pub const Square: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "square", "regular");
pub const SquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "square-fill", "regular");
pub const SquareHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "square-half", "regular");
pub const Stack: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stack", "regular");
pub const StackOverflow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stack-overflow", "regular");
pub const Star: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "star", "regular");
pub const StarFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "star-fill", "regular");
pub const StarHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "star-half", "regular");
pub const Stars: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stars", "regular");
pub const Steam: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "steam", "regular");
pub const Stickies: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stickies", "regular");
pub const StickiesFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stickies-fill", "regular");
pub const Sticky: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sticky", "regular");
pub const StickyFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sticky-fill", "regular");
pub const Stop: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stop", "regular");
pub const StopBtn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stop-btn", "regular");
pub const StopBtnFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stop-btn-fill", "regular");
pub const StopCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stop-circle", "regular");
pub const StopCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stop-circle-fill", "regular");
pub const StopFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stop-fill", "regular");
pub const Stoplights: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stoplights", "regular");
pub const StoplightsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stoplights-fill", "regular");
pub const Stopwatch: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stopwatch", "regular");
pub const StopwatchFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stopwatch-fill", "regular");
pub const Strava: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "strava", "regular");
pub const Stripe: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "stripe", "regular");
pub const Subscript: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "subscript", "regular");
pub const Substack: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "substack", "regular");
pub const Subtract: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "subtract", "regular");
pub const SuitClub: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suit-club", "regular");
pub const SuitClubFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suit-club-fill", "regular");
pub const SuitDiamond: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suit-diamond", "regular");
pub const SuitDiamondFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suit-diamond-fill", "regular");
pub const SuitHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suit-heart", "regular");
pub const SuitHeartFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suit-heart-fill", "regular");
pub const SuitSpade: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suit-spade", "regular");
pub const SuitSpadeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suit-spade-fill", "regular");
pub const Suitcase: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suitcase", "regular");
pub const SuitcaseFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suitcase-fill", "regular");
pub const SuitcaseLg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suitcase-lg", "regular");
pub const SuitcaseLgFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suitcase-lg-fill", "regular");
pub const Suitcase2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suitcase2", "regular");
pub const Suitcase2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "suitcase2-fill", "regular");
pub const Sun: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sun", "regular");
pub const SunFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sun-fill", "regular");
pub const Sunglasses: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sunglasses", "regular");
pub const Sunrise: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sunrise", "regular");
pub const SunriseFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sunrise-fill", "regular");
pub const Sunset: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sunset", "regular");
pub const SunsetFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "sunset-fill", "regular");
pub const Superscript: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "superscript", "regular");
pub const SymmetryHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "symmetry-horizontal", "regular");
pub const SymmetryVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "symmetry-vertical", "regular");
pub const Table: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "table", "regular");
pub const Tablet: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tablet", "regular");
pub const TabletFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tablet-fill", "regular");
pub const TabletLandscape: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tablet-landscape", "regular");
pub const TabletLandscapeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tablet-landscape-fill", "regular");
pub const Tag: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tag", "regular");
pub const TagFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tag-fill", "regular");
pub const Tags: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tags", "regular");
pub const TagsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tags-fill", "regular");
pub const TaxiFront: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "taxi-front", "regular");
pub const TaxiFrontFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "taxi-front-fill", "regular");
pub const Telegram: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telegram", "regular");
pub const Telephone: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone", "regular");
pub const TelephoneFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-fill", "regular");
pub const TelephoneForward: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-forward", "regular");
pub const TelephoneForwardFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-forward-fill", "regular");
pub const TelephoneInbound: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-inbound", "regular");
pub const TelephoneInboundFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-inbound-fill", "regular");
pub const TelephoneMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-minus", "regular");
pub const TelephoneMinusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-minus-fill", "regular");
pub const TelephoneOutbound: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-outbound", "regular");
pub const TelephoneOutboundFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-outbound-fill", "regular");
pub const TelephonePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-plus", "regular");
pub const TelephonePlusFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-plus-fill", "regular");
pub const TelephoneX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-x", "regular");
pub const TelephoneXFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "telephone-x-fill", "regular");
pub const TencentQq: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tencent-qq", "regular");
pub const Terminal: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "terminal", "regular");
pub const TerminalDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "terminal-dash", "regular");
pub const TerminalFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "terminal-fill", "regular");
pub const TerminalPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "terminal-plus", "regular");
pub const TerminalSplit: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "terminal-split", "regular");
pub const TerminalX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "terminal-x", "regular");
pub const TextCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "text-center", "regular");
pub const TextIndentLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "text-indent-left", "regular");
pub const TextIndentRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "text-indent-right", "regular");
pub const TextLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "text-left", "regular");
pub const TextParagraph: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "text-paragraph", "regular");
pub const TextRight: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "text-right", "regular");
pub const TextWrap: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "text-wrap", "regular");
pub const Textarea: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "textarea", "regular");
pub const TextareaResize: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "textarea-resize", "regular");
pub const TextareaT: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "textarea-t", "regular");
pub const Thermometer: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "thermometer", "regular");
pub const ThermometerHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "thermometer-half", "regular");
pub const ThermometerHigh: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "thermometer-high", "regular");
pub const ThermometerLow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "thermometer-low", "regular");
pub const ThermometerSnow: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "thermometer-snow", "regular");
pub const ThermometerSun: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "thermometer-sun", "regular");
pub const Threads: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "threads", "regular");
pub const ThreadsFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "threads-fill", "regular");
pub const ThreeDots: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "three-dots", "regular");
pub const ThreeDotsVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "three-dots-vertical", "regular");
pub const Thunderbolt: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "thunderbolt", "regular");
pub const ThunderboltFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "thunderbolt-fill", "regular");
pub const Ticket: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ticket", "regular");
pub const TicketDetailed: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ticket-detailed", "regular");
pub const TicketDetailedFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ticket-detailed-fill", "regular");
pub const TicketFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ticket-fill", "regular");
pub const TicketPerforated: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ticket-perforated", "regular");
pub const TicketPerforatedFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ticket-perforated-fill", "regular");
pub const Tiktok: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tiktok", "regular");
pub const ToggleOff: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "toggle-off", "regular");
pub const ToggleOn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "toggle-on", "regular");
pub const Toggle2Off: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "toggle2-off", "regular");
pub const Toggle2On: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "toggle2-on", "regular");
pub const Toggles: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "toggles", "regular");
pub const Toggles2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "toggles2", "regular");
pub const Tools: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tools", "regular");
pub const Tornado: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tornado", "regular");
pub const TrainFreightFront: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "train-freight-front", "regular");
pub const TrainFreightFrontFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "train-freight-front-fill", "regular");
pub const TrainFront: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "train-front", "regular");
pub const TrainFrontFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "train-front-fill", "regular");
pub const TrainLightrailFront: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "train-lightrail-front", "regular");
pub const TrainLightrailFrontFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "train-lightrail-front-fill", "regular");
pub const Translate: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "translate", "regular");
pub const Transparency: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "transparency", "regular");
pub const Trash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "trash", "regular");
pub const TrashFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "trash-fill", "regular");
pub const Trash2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "trash2", "regular");
pub const Trash2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "trash2-fill", "regular");
pub const Trash3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "trash3", "regular");
pub const Trash3Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "trash3-fill", "regular");
pub const Tree: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tree", "regular");
pub const TreeFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tree-fill", "regular");
pub const Trello: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "trello", "regular");
pub const Triangle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "triangle", "regular");
pub const TriangleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "triangle-fill", "regular");
pub const TriangleHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "triangle-half", "regular");
pub const Trophy: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "trophy", "regular");
pub const TrophyFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "trophy-fill", "regular");
pub const TropicalStorm: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tropical-storm", "regular");
pub const Truck: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "truck", "regular");
pub const TruckFlatbed: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "truck-flatbed", "regular");
pub const TruckFront: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "truck-front", "regular");
pub const TruckFrontFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "truck-front-fill", "regular");
pub const Tsunami: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tsunami", "regular");
pub const Tux: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tux", "regular");
pub const Tv: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tv", "regular");
pub const TvFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "tv-fill", "regular");
pub const Twitch: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "twitch", "regular");
pub const Twitter: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "twitter", "regular");
pub const TwitterX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "twitter-x", "regular");
pub const Type: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "type", "regular");
pub const TypeBold: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "type-bold", "regular");
pub const TypeH1: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "type-h1", "regular");
pub const TypeH2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "type-h2", "regular");
pub const TypeH3: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "type-h3", "regular");
pub const TypeH4: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "type-h4", "regular");
pub const TypeH5: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "type-h5", "regular");
pub const TypeH6: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "type-h6", "regular");
pub const TypeItalic: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "type-italic", "regular");
pub const TypeStrikethrough: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "type-strikethrough", "regular");
pub const TypeUnderline: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "type-underline", "regular");
pub const Typescript: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "typescript", "regular");
pub const Ubuntu: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ubuntu", "regular");
pub const UiChecks: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ui-checks", "regular");
pub const UiChecksGrid: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ui-checks-grid", "regular");
pub const UiRadios: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ui-radios", "regular");
pub const UiRadiosGrid: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "ui-radios-grid", "regular");
pub const Umbrella: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "umbrella", "regular");
pub const UmbrellaFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "umbrella-fill", "regular");
pub const Unindent: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "unindent", "regular");
pub const Union: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "union", "regular");
pub const Unity: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "unity", "regular");
pub const UniversalAccess: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "universal-access", "regular");
pub const UniversalAccessCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "universal-access-circle", "regular");
pub const Unlock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "unlock", "regular");
pub const UnlockFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "unlock-fill", "regular");
pub const Unlock2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "unlock2", "regular");
pub const Unlock2Fill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "unlock2-fill", "regular");
pub const Upc: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "upc", "regular");
pub const UpcScan: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "upc-scan", "regular");
pub const Upload: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "upload", "regular");
pub const Usb: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb", "regular");
pub const UsbC: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb-c", "regular");
pub const UsbCFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb-c-fill", "regular");
pub const UsbDrive: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb-drive", "regular");
pub const UsbDriveFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb-drive-fill", "regular");
pub const UsbFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb-fill", "regular");
pub const UsbMicro: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb-micro", "regular");
pub const UsbMicroFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb-micro-fill", "regular");
pub const UsbMini: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb-mini", "regular");
pub const UsbMiniFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb-mini-fill", "regular");
pub const UsbPlug: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb-plug", "regular");
pub const UsbPlugFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb-plug-fill", "regular");
pub const UsbSymbol: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "usb-symbol", "regular");
pub const Valentine: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "valentine", "regular");
pub const Valentine2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "valentine2", "regular");
pub const VectorPen: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "vector-pen", "regular");
pub const ViewList: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "view-list", "regular");
pub const ViewStacked: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "view-stacked", "regular");
pub const Vignette: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "vignette", "regular");
pub const Vimeo: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "vimeo", "regular");
pub const Vinyl: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "vinyl", "regular");
pub const VinylFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "vinyl-fill", "regular");
pub const Virus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "virus", "regular");
pub const Virus2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "virus2", "regular");
pub const Voicemail: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "voicemail", "regular");
pub const VolumeDown: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "volume-down", "regular");
pub const VolumeDownFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "volume-down-fill", "regular");
pub const VolumeMute: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "volume-mute", "regular");
pub const VolumeMuteFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "volume-mute-fill", "regular");
pub const VolumeOff: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "volume-off", "regular");
pub const VolumeOffFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "volume-off-fill", "regular");
pub const VolumeUp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "volume-up", "regular");
pub const VolumeUpFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "volume-up-fill", "regular");
pub const Vr: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "vr", "regular");
pub const Wallet: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wallet", "regular");
pub const WalletFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wallet-fill", "regular");
pub const Wallet2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wallet2", "regular");
pub const Watch: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "watch", "regular");
pub const Water: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "water", "regular");
pub const Webcam: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "webcam", "regular");
pub const WebcamFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "webcam-fill", "regular");
pub const Wechat: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wechat", "regular");
pub const Whatsapp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "whatsapp", "regular");
pub const Wifi: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wifi", "regular");
pub const Wifi1: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wifi-1", "regular");
pub const Wifi2: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wifi-2", "regular");
pub const WifiOff: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wifi-off", "regular");
pub const Wikipedia: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wikipedia", "regular");
pub const Wind: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wind", "regular");
pub const Window: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "window", "regular");
pub const WindowDash: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "window-dash", "regular");
pub const WindowDesktop: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "window-desktop", "regular");
pub const WindowDock: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "window-dock", "regular");
pub const WindowFullscreen: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "window-fullscreen", "regular");
pub const WindowPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "window-plus", "regular");
pub const WindowSidebar: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "window-sidebar", "regular");
pub const WindowSplit: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "window-split", "regular");
pub const WindowStack: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "window-stack", "regular");
pub const WindowX: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "window-x", "regular");
pub const Windows: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "windows", "regular");
pub const Wordpress: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wordpress", "regular");
pub const Wrench: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wrench", "regular");
pub const WrenchAdjustable: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wrench-adjustable", "regular");
pub const WrenchAdjustableCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wrench-adjustable-circle", "regular");
pub const WrenchAdjustableCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "wrench-adjustable-circle-fill", "regular");
pub const X: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "x", "regular");
pub const XCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "x-circle", "regular");
pub const XCircleFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "x-circle-fill", "regular");
pub const XDiamond: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "x-diamond", "regular");
pub const XDiamondFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "x-diamond-fill", "regular");
pub const XLg: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "x-lg", "regular");
pub const XOctagon: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "x-octagon", "regular");
pub const XOctagonFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "x-octagon-fill", "regular");
pub const XSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "x-square", "regular");
pub const XSquareFill: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "x-square-fill", "regular");
pub const Xbox: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "xbox", "regular");
pub const Yelp: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "yelp", "regular");
pub const YinYang: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "yin-yang", "regular");
pub const Youtube: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "youtube", "regular");
pub const ZoomIn: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "zoom-in", "regular");
pub const ZoomOut: super::PackIcon = super::PackIcon::new(super::IconPack::Bootstrap, "zoom-out", "regular");
