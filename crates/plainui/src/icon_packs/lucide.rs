// lucide icons (pinned upstream: https://github.com/lucide-icons/lucide, license: ISC).

pub const BLOB: &[u8] = include_bytes!("../../assets/icons/lucide.blob");

/// (key `<style>/<name>`, byte offset, byte length), sorted by key.
pub const INDEX: &[(&str, u32, u32)] = &[
    ("regular/a-arrow-down", 0, 365),
    ("regular/a-arrow-up", 365, 365),
    ("regular/a-large-small", 730, 407),
    ("regular/activity", 1137, 359),
    ("regular/ad", 1496, 450),
    ("regular/air-vent", 1946, 430),
    ("regular/airplay", 2376, 341),
    ("regular/alarm-clock", 2717, 402),
    ("regular/alarm-clock-check", 3119, 404),
    ("regular/alarm-clock-minus", 3523, 398),
    ("regular/alarm-clock-off", 3921, 428),
    ("regular/alarm-clock-plus", 4349, 423),
    ("regular/alarm-smoke", 4772, 498),
    ("regular/align-center-horizontal", 5270, 474),
    ("regular/align-center-vertical", 5744, 474),
    ("regular/align-end-horizontal", 6218, 351),
    ("regular/align-end-vertical", 6569, 351),
    ("regular/align-horizontal-distribute-center", 6920, 425),
    ("regular/align-horizontal-distribute-end", 7345, 377),
    ("regular/align-horizontal-distribute-start", 7722, 376),
    ("regular/align-horizontal-justify-center", 8098, 352),
    ("regular/align-horizontal-justify-end", 8450, 352),
    ("regular/align-horizontal-justify-start", 8802, 351),
    ("regular/align-horizontal-space-around", 9153, 322),
    ("regular/align-horizontal-space-between", 9475, 376),
    ("regular/align-start-horizontal", 9851, 350),
    ("regular/align-start-vertical", 10201, 350),
    ("regular/align-vertical-distribute-center", 10551, 425),
    ("regular/align-vertical-distribute-end", 10976, 377),
    ("regular/align-vertical-distribute-start", 11353, 376),
    ("regular/align-vertical-justify-center", 11729, 352),
    ("regular/align-vertical-justify-end", 12081, 352),
    ("regular/align-vertical-justify-start", 12433, 351),
    ("regular/align-vertical-space-around", 12784, 322),
    ("regular/align-vertical-space-between", 13106, 376),
    ("regular/ambulance", 13482, 569),
    ("regular/ampersand", 14051, 351),
    ("regular/ampersands", 14402, 416),
    ("regular/amphora", 14818, 515),
    ("regular/anchor", 15333, 350),
    ("regular/angle", 15683, 301),
    ("regular/antenna", 15984, 380),
    ("regular/anvil", 16364, 488),
    ("regular/aperture", 16852, 459),
    ("regular/app-window", 17311, 346),
    ("regular/app-window-mac", 17657, 351),
    ("regular/app-window-mac-minus", 18008, 374),
    ("regular/app-window-mac-plus", 18382, 395),
    ("regular/app-window-mac-x", 18777, 411),
    ("regular/app-window-minus", 19188, 395),
    ("regular/app-window-plus", 19583, 416),
    ("regular/app-window-x", 19999, 432),
    ("regular/apple", 20431, 428),
    ("regular/archive", 20859, 355),
    ("regular/archive-arrow-down", 21214, 416),
    ("regular/archive-arrow-up", 21630, 410),
    ("regular/archive-x", 22040, 386),
    ("regular/armchair", 22426, 453),
    ("regular/armenian-dram", 22879, 311),
    ("regular/arrow-big-down", 23190, 402),
    ("regular/arrow-big-down-dash", 23592, 432),
    ("regular/arrow-big-left", 24024, 410),
    ("regular/arrow-big-left-dash", 24434, 432),
    ("regular/arrow-big-right", 24866, 408),
    ("regular/arrow-big-right-dash", 25274, 431),
    ("regular/arrow-big-up", 25705, 404),
    ("regular/arrow-big-up-dash", 26109, 435),
    ("regular/arrow-down", 26544, 276),
    ("regular/arrow-down-0-1", 26820, 381),
    ("regular/arrow-down-1-0", 27201, 381),
    ("regular/arrow-down-a-z", 27582, 379),
    ("regular/arrow-down-from-line", 27961, 299),
    ("regular/arrow-down-left", 28260, 274),
    ("regular/arrow-down-narrow-wide", 28534, 348),
    ("regular/arrow-down-right", 28882, 274),
    ("regular/arrow-down-to-dot", 29156, 311),
    ("regular/arrow-down-to-line", 29467, 300),
    ("regular/arrow-down-up", 29767, 329),
    ("regular/arrow-down-wide-narrow", 30096, 348),
    ("regular/arrow-down-z-a", 30444, 380),
    ("regular/arrow-left", 30824, 276),
    ("regular/arrow-left-from-line", 31100, 299),
    ("regular/arrow-left-right", 31399, 329),
    ("regular/arrow-left-to-line", 31728, 299),
    ("regular/arrow-right", 32027, 275),
    ("regular/arrow-right-from-line", 32302, 300),
    ("regular/arrow-right-left", 32602, 329),
    ("regular/arrow-right-to-line", 32931, 301),
    ("regular/arrow-up", 33232, 275),
    ("regular/arrow-up-0-1", 33507, 380),
    ("regular/arrow-up-1-0", 33887, 380),
    ("regular/arrow-up-a-z", 34267, 378),
    ("regular/arrow-up-down", 34645, 329),
    ("regular/arrow-up-from-dot", 34974, 310),
    ("regular/arrow-up-from-line", 35284, 300),
    ("regular/arrow-up-left", 35584, 274),
    ("regular/arrow-up-narrow-wide", 35858, 349),
    ("regular/arrow-up-right", 36207, 274),
    ("regular/arrow-up-to-line", 36481, 300),
    ("regular/arrow-up-wide-narrow", 36781, 349),
    ("regular/arrow-up-z-a", 37130, 379),
    ("regular/arrows-from-axis-dashed-horizontal", 37509, 429),
    ("regular/arrows-from-axis-dashed-vertical", 37938, 432),
    ("regular/arrows-from-axis-horizontal", 38370, 355),
    ("regular/arrows-from-axis-vertical", 38725, 356),
    ("regular/arrows-to-axis-dashed-horizontal", 39081, 432),
    ("regular/arrows-to-axis-dashed-vertical", 39513, 431),
    ("regular/arrows-to-axis-horizontal", 39944, 356),
    ("regular/arrows-to-axis-vertical", 40300, 355),
    ("regular/arrows-up-from-line", 40655, 353),
    ("regular/asterisk", 41008, 321),
    ("regular/asterism", 41329, 461),
    ("regular/astroid", 41790, 419),
    ("regular/at-sign", 42209, 313),
    ("regular/atom", 42522, 536),
    ("regular/audio-lines", 43058, 367),
    ("regular/audio-lines-off", 43425, 451),
    ("regular/audio-lines-x", 43876, 425),
    ("regular/audio-waveform", 44301, 339),
    ("regular/avocado", 44640, 411),
    ("regular/award", 45051, 390),
    ("regular/axe", 45441, 494),
    ("regular/axis-3d", 45935, 358),
    ("regular/azerbaijani-manat", 46293, 288),
    ("regular/baby", 46581, 490),
    ("regular/backpack", 47071, 466),
    ("regular/bacon", 47537, 556),
    ("regular/badge", 48093, 395),
    ("regular/badge-cent", 48488, 459),
    ("regular/badge-check", 48947, 430),
    ("regular/badge-dollar-sign", 49377, 477),
    ("regular/badge-euro", 49854, 459),
    ("regular/badge-exclamation-point", 50313, 485),
    ("regular/badge-indian-rupee", 50798, 485),
    ("regular/badge-info", 51283, 484),
    ("regular/badge-japanese-yen", 51767, 497),
    ("regular/badge-minus", 52264, 438),
    ("regular/badge-percent", 52702, 473),
    ("regular/badge-plus", 53175, 481),
    ("regular/badge-pound-sterling", 53656, 488),
    ("regular/badge-question-mark", 54144, 475),
    ("regular/badge-russian-ruble", 54619, 462),
    ("regular/badge-swiss-franc", 55081, 471),
    ("regular/badge-turkish-lira", 55552, 460),
    ("regular/badge-x", 56012, 479),
    ("regular/baggage-claim", 56491, 458),
    ("regular/balcony", 56949, 442),
    ("regular/ball-wave", 57391, 436),
    ("regular/balloon", 57827, 373),
    ("regular/ban", 58200, 299),
    ("regular/banana", 58499, 431),
    ("regular/bandage", 58930, 443),
    ("regular/bangladeshi-taka", 59373, 310),
    ("regular/banknote", 59683, 346),
    ("regular/banknote-arrow-down", 60029, 439),
    ("regular/banknote-arrow-up", 60468, 440),
    ("regular/banknote-check", 60908, 422),
    ("regular/banknote-x", 61330, 437),
    ("regular/barcode", 61767, 343),
    ("regular/barrel", 62110, 512),
    ("regular/baseball", 62622, 459),
    ("regular/baseline", 63081, 301),
    ("regular/basketball", 63382, 399),
    ("regular/bath", 63781, 412),
    ("regular/battery", 64193, 300),
    ("regular/battery-charging", 64493, 408),
    ("regular/battery-exclamation-point", 64901, 410),
    ("regular/battery-full", 65311, 374),
    ("regular/battery-low", 65685, 325),
    ("regular/battery-medium", 66010, 351),
    ("regular/battery-plus", 66361, 424),
    ("regular/beach-ball", 66785, 333),
    ("regular/beaker", 67118, 327),
    ("regular/bean", 67445, 410),
    ("regular/bean-off", 67855, 510),
    ("regular/bed", 68365, 333),
    ("regular/bed-double", 68698, 384),
    ("regular/bed-single", 69082, 360),
    ("regular/beef", 69442, 485),
    ("regular/beef-off", 69927, 626),
    ("regular/beer", 70553, 547),
    ("regular/beer-off", 71100, 657),
    ("regular/belarusian-ruble", 71757, 317),
    ("regular/bell", 72074, 407),
    ("regular/bell-check", 72481, 473),
    ("regular/bell-dot", 72954, 446),
    ("regular/bell-electric", 73400, 457),
    ("regular/bell-minus", 73857, 427),
    ("regular/bell-off", 74284, 454),
    ("regular/bell-plus", 74738, 447),
    ("regular/bell-ring", 75185, 485),
    ("regular/between-horizontal-end", 75670, 358),
    ("regular/between-horizontal-start", 76028, 356),
    ("regular/between-vertical-end", 76384, 357),
    ("regular/between-vertical-start", 76741, 357),
    ("regular/biceps-flexed", 77098, 515),
    ("regular/binary", 77613, 427),
    ("regular/binoculars", 78040, 616),
    ("regular/biohazard", 78656, 694),
    ("regular/bird", 79350, 442),
    ("regular/birdhouse", 79792, 430),
    ("regular/bitcoin", 80222, 465),
    ("regular/blend", 80687, 290),
    ("regular/blender", 80977, 552),
    ("regular/blinds", 81529, 403),
    ("regular/blocks", 81932, 381),
    ("regular/bluetooth", 82313, 262),
    ("regular/bluetooth-connected", 82575, 348),
    ("regular/bluetooth-off", 82923, 322),
    ("regular/bluetooth-searching", 83245, 335),
    ("regular/bolt", 83580, 393),
    ("regular/bomb", 83973, 384),
    ("regular/bone", 84357, 429),
    ("regular/bone-fracture", 84786, 751),
    ("regular/book", 85537, 323),
    ("regular/book-a", 85860, 381),
    ("regular/book-audio", 86241, 394),
    ("regular/book-bookmark", 86635, 437),
    ("regular/book-check", 87072, 354),
    ("regular/book-copy", 87426, 421),
    ("regular/book-dashed", 87847, 584),
    ("regular/book-down", 88431, 378),
    ("regular/book-exclamation-point", 88809, 374),
    ("regular/book-headphones", 89183, 435),
    ("regular/book-heart", 89618, 438),
    ("regular/book-image", 90056, 414),
    ("regular/book-key", 90470, 416),
    ("regular/book-lock", 90886, 424),
    ("regular/book-minus", 91310, 347),
    ("regular/book-open", 91657, 414),
    ("regular/book-open-check", 92071, 452),
    ("regular/book-open-text", 92523, 510),
    ("regular/book-plus", 93033, 371),
    ("regular/book-search", 93404, 405),
    ("regular/book-text", 93809, 370),
    ("regular/book-type", 94179, 400),
    ("regular/book-up", 94579, 378),
    ("regular/book-up-2", 94957, 428),
    ("regular/book-user", 95385, 395),
    ("regular/book-x", 95780, 382),
    ("regular/bookmark", 96162, 355),
    ("regular/bookmark-check", 96517, 385),
    ("regular/bookmark-minus", 96902, 380),
    ("regular/bookmark-off", 97282, 401),
    ("regular/bookmark-plus", 97683, 404),
    ("regular/bookmark-x", 98087, 414),
    ("regular/boom-box", 98501, 472),
    ("regular/bot", 98973, 398),
    ("regular/bot-check", 99371, 426),
    ("regular/bot-message-square", 99797, 476),
    ("regular/bot-minus", 100273, 419),
    ("regular/bot-off", 100692, 476),
    ("regular/bot-plus", 101168, 444),
    ("regular/bot-x", 101612, 451),
    ("regular/bottle-wine", 102063, 446),
    ("regular/bow-arrow", 102509, 610),
    ("regular/bowl-chopsticks", 103119, 437),
    ("regular/bowling", 103556, 562),
    ("regular/box", 104118, 416),
    ("regular/box-dashed", 104534, 728),
    ("regular/boxes", 105262, 826),
    ("regular/boxes-linked", 106088, 860),
    ("regular/boxing-glove", 106948, 469),
    ("regular/braces", 107417, 394),
    ("regular/braces-sigma", 107811, 543),
    ("regular/brackets", 108354, 334),
    ("regular/brain", 108688, 629),
    ("regular/brain-circuit", 109317, 774),
    ("regular/brain-cog", 110091, 1000),
    ("regular/brain-off", 111091, 695),
    ("regular/brick-wall", 111786, 443),
    ("regular/brick-wall-fire", 112229, 553),
    ("regular/brick-wall-shield", 112782, 673),
    ("regular/bridge", 113455, 402),
    ("regular/briefcase", 113857, 333),
    ("regular/briefcase-business", 114190, 404),
    ("regular/briefcase-conveyor-belt", 114594, 455),
    ("regular/briefcase-medical", 115049, 431),
    ("regular/briefcase-plus", 115480, 415),
    ("regular/bring-to-front", 115895, 410),
    ("regular/broccoli", 116305, 592),
    ("regular/broom", 116897, 467),
    ("regular/broom-sparkles", 117364, 613),
    ("regular/brush", 117977, 413),
    ("regular/brush-cleaning", 118390, 486),
    ("regular/bubbles", 118876, 393),
    ("regular/bug", 119269, 638),
    ("regular/bug-off", 119907, 680),
    ("regular/bug-play", 120587, 670),
    ("regular/bug-stop", 121257, 602),
    ("regular/bug-x", 121859, 607),
    ("regular/building", 122466, 568),
    ("regular/building-complex", 123034, 458),
    ("regular/building-complex-plus", 123492, 530),
    ("regular/bus", 124022, 507),
    ("regular/bus-front", 124529, 477),
    ("regular/cable", 125006, 551),
    ("regular/cable-car", 125557, 454),
    ("regular/cake", 126011, 520),
    ("regular/cake-slice", 126531, 453),
    ("regular/calculator", 126984, 545),
    ("regular/calendar", 127529, 345),
    ("regular/calendar-1", 127874, 372),
    ("regular/calendar-arrow-down", 128246, 429),
    ("regular/calendar-arrow-left", 128675, 426),
    ("regular/calendar-arrow-right", 129101, 428),
    ("regular/calendar-arrow-up", 129529, 426),
    ("regular/calendar-check", 129955, 375),
    ("regular/calendar-check-2", 130330, 528),
    ("regular/calendar-chevrons-left", 130858, 429),
    ("regular/calendar-chevrons-right", 131287, 429),
    ("regular/calendar-clock", 131716, 447),
    ("regular/calendar-cog", 132163, 723),
    ("regular/calendar-days", 132886, 505),
    ("regular/calendar-fold", 133391, 442),
    ("regular/calendar-heart", 133833, 491),
    ("regular/calendar-minus", 134324, 392),
    ("regular/calendar-minus-2", 134716, 370),
    ("regular/calendar-off", 135086, 454),
    ("regular/calendar-plus", 135540, 419),
    ("regular/calendar-plus-2", 135959, 395),
    ("regular/calendar-range", 136354, 449),
    ("regular/calendar-rss", 136803, 469),
    ("regular/calendar-search", 137272, 442),
    ("regular/calendar-sync", 137714, 529),
    ("regular/calendar-x", 138243, 399),
    ("regular/calendar-x-2", 138642, 419),
    ("regular/calendars", 139061, 449),
    ("regular/camcorder", 139510, 424),
    ("regular/camcorder-off", 139934, 522),
    ("regular/camera", 140456, 451),
    ("regular/camera-off", 140907, 504),
    ("regular/can", 141411, 447),
    ("regular/can-soda", 141858, 487),
    ("regular/candy", 142345, 650),
    ("regular/candy-cane", 142995, 470),
    ("regular/candy-off", 143465, 706),
    ("regular/cannabis", 144171, 500),
    ("regular/cannabis-off", 144671, 699),
    ("regular/cap", 145370, 519),
    ("regular/captions", 145889, 324),
    ("regular/captions-off", 146213, 424),
    ("regular/car", 146637, 502),
    ("regular/car-battery", 147139, 396),
    ("regular/car-front", 147535, 464),
    ("regular/car-taxi-front", 147999, 488),
    ("regular/caravan", 148487, 460),
    ("regular/card-sim", 148947, 449),
    ("regular/carets-from-axis-dashed-horizontal", 149396, 522),
    ("regular/carets-from-axis-dashed-vertical", 149918, 531),
    ("regular/carets-from-axis-horizontal", 150449, 447),
    ("regular/carets-from-axis-vertical", 150896, 458),
    ("regular/carets-to-axis-dashed-horizontal", 151354, 522),
    ("regular/carets-to-axis-dashed-vertical", 151876, 523),
    ("regular/carets-to-axis-horizontal", 152399, 446),
    ("regular/carets-to-axis-vertical", 152845, 450),
    ("regular/carrot", 153295, 398),
    ("regular/carton", 153693, 422),
    ("regular/carton-off", 154115, 526),
    ("regular/case-lower", 154641, 352),
    ("regular/case-sensitive", 154993, 375),
    ("regular/case-upper", 155368, 406),
    ("regular/cassette-tape", 155774, 448),
    ("regular/cast", 156222, 411),
    ("regular/castle", 156633, 463),
    ("regular/cat", 157096, 528),
    ("regular/cctv", 157624, 572),
    ("regular/cctv-off", 158196, 607),
    ("regular/certificate", 158803, 514),
    ("regular/chart-area", 159317, 426),
    ("regular/chart-bar", 159743, 333),
    ("regular/chart-bar-big", 160076, 367),
    ("regular/chart-bar-decreasing", 160443, 333),
    ("regular/chart-bar-increasing", 160776, 333),
    ("regular/chart-bar-stacked", 161109, 416),
    ("regular/chart-bell-curve", 161525, 313),
    ("regular/chart-candlestick", 161838, 462),
    ("regular/chart-column", 162300, 336),
    ("regular/chart-column-big", 162636, 367),
    ("regular/chart-column-decreasing", 163003, 336),
    ("regular/chart-column-increasing", 163339, 336),
    ("regular/chart-column-stacked", 163675, 417),
    ("regular/chart-gantt", 164092, 334),
    ("regular/chart-line", 164426, 295),
    ("regular/chart-network", 164721, 483),
    ("regular/chart-no-axes-column", 165204, 295),
    ("regular/chart-no-axes-column-decreasing", 165499, 295),
    ("regular/chart-no-axes-column-increasing", 165794, 295),
    ("regular/chart-no-axes-combined", 166089, 450),
    ("regular/chart-no-axes-gantt", 166539, 294),
    ("regular/chart-pie", 166833, 385),
    ("regular/chart-quadrant", 167218, 551),
    ("regular/chart-radar", 167769, 376),
    ("regular/chart-scatter", 168145, 562),
    ("regular/chart-spline", 168707, 326),
    ("regular/check", 169033, 252),
    ("regular/check-check", 169285, 289),
    ("regular/check-line", 169574, 298),
    ("regular/cheese", 169872, 691),
    ("regular/chef-hat", 170563, 525),
    ("regular/cherry", 171088, 495),
    ("regular/chess-bishop", 171583, 483),
    ("regular/chess-king", 172066, 531),
    ("regular/chess-knight", 172597, 535),
    ("regular/chess-pawn", 173132, 425),
    ("regular/chess-queen", 173557, 630),
    ("regular/chess-rook", 174187, 486),
    ("regular/chevron-down", 174673, 249),
    ("regular/chevron-first", 174922, 275),
    ("regular/chevron-last", 175197, 275),
    ("regular/chevron-left", 175472, 251),
    ("regular/chevron-right", 175723, 250),
    ("regular/chevron-up", 175973, 251),
    ("regular/chevrons-down", 176224, 279),
    ("regular/chevrons-down-up", 176503, 279),
    ("regular/chevrons-down-up-offset", 176782, 280),
    ("regular/chevrons-from-axis-dashed-horizontal", 177062, 380),
    ("regular/chevrons-from-axis-dashed-vertical", 177442, 377),
    ("regular/chevrons-from-axis-horizontal", 177819, 304),
    ("regular/chevrons-from-axis-vertical", 178123, 304),
    ("regular/chevrons-left", 178427, 282),
    ("regular/chevrons-left-right", 178709, 279),
    ("regular/chevrons-left-right-ellipsis", 178988, 359),
    ("regular/chevrons-right", 179347, 281),
    ("regular/chevrons-right-left", 179628, 281),
    ("regular/chevrons-right-left-offset", 179909, 281),
    ("regular/chevrons-to-axis-dashed-horizontal", 180190, 382),
    ("regular/chevrons-to-axis-dashed-vertical", 180572, 377),
    ("regular/chevrons-to-axis-horizontal", 180949, 306),
    ("regular/chevrons-to-axis-vertical", 181255, 304),
    ("regular/chevrons-up", 181559, 282),
    ("regular/chevrons-up-down", 181841, 279),
    ("regular/chocolate-bar", 182120, 641),
    ("regular/church", 182761, 518),
    ("regular/cigarette", 183279, 432),
    ("regular/cigarette-off", 183711, 461),
    ("regular/cinema", 184172, 488),
    ("regular/circle", 184660, 257),
    ("regular/circle-arrow-down", 184917, 311),
    ("regular/circle-arrow-down-left-exit", 185228, 315),
    ("regular/circle-arrow-down-right-exit", 185543, 318),
    ("regular/circle-arrow-left", 185861, 312),
    ("regular/circle-arrow-right", 186173, 312),
    ("regular/circle-arrow-up", 186485, 313),
    ("regular/circle-arrow-up-left-exit", 186798, 311),
    ("regular/circle-arrow-up-right-exit", 187109, 314),
    ("regular/circle-bounce", 187423, 319),
    ("regular/circle-check", 187742, 292),
    ("regular/circle-check-big", 188034, 299),
    ("regular/circle-chevron-down", 188333, 288),
    ("regular/circle-chevron-left", 188621, 288),
    ("regular/circle-chevron-right", 188909, 287),
    ("regular/circle-chevron-up", 189196, 287),
    ("regular/circle-chevrons-down", 189483, 316),
    ("regular/circle-chevrons-left", 189799, 317),
    ("regular/circle-chevrons-right", 190116, 318),
    ("regular/circle-chevrons-up", 190434, 319),
    ("regular/circle-dashed", 190753, 610),
    ("regular/circle-dashed-check", 191363, 645),
    ("regular/circle-divide", 192008, 386),
    ("regular/circle-dollar-sign", 192394, 339),
    ("regular/circle-dot", 192733, 293),
    ("regular/circle-dot-dashed", 193026, 638),
    ("regular/circle-ellipsis", 193664, 337),
    ("regular/circle-equal", 194001, 307),
    ("regular/circle-euro", 194308, 321),
    ("regular/circle-exclamation-point", 194629, 347),
    ("regular/circle-fading-arrow-up", 194976, 513),
    ("regular/circle-fading-check", 195489, 492),
    ("regular/circle-fading-play", 195981, 566),
    ("regular/circle-fading-plus", 196547, 506),
    ("regular/circle-gauge", 197053, 334),
    ("regular/circle-letter-a", 197387, 341),
    ("regular/circle-letter-b", 197728, 416),
    ("regular/circle-letter-c", 198144, 301),
    ("regular/circle-letter-d", 198445, 349),
    ("regular/circle-letter-e", 198794, 344),
    ("regular/circle-letter-f", 199138, 327),
    ("regular/circle-letter-g", 199465, 331),
    ("regular/circle-letter-h", 199796, 330),
    ("regular/circle-letter-i", 200126, 282),
    ("regular/circle-letter-j", 200408, 300),
    ("regular/circle-letter-k", 200708, 334),
    ("regular/circle-letter-l", 201042, 301),
    ("regular/circle-letter-m", 201343, 361),
    ("regular/circle-letter-n", 201704, 347),
    ("regular/circle-letter-o", 202051, 293),
    ("regular/circle-letter-p", 202344, 318),
    ("regular/circle-letter-p-off", 202662, 469),
    ("regular/circle-letter-q", 203131, 324),
    ("regular/circle-letter-r", 203455, 345),
    ("regular/circle-letter-s", 203800, 316),
    ("regular/circle-letter-t", 204116, 305),
    ("regular/circle-letter-u", 204421, 297),
    ("regular/circle-letter-v", 204718, 311),
    ("regular/circle-letter-w", 205029, 383),
    ("regular/circle-letter-x", 205412, 308),
    ("regular/circle-letter-y", 205720, 311),
    ("regular/circle-letter-z", 206031, 336),
    ("regular/circle-list", 206367, 408),
    ("regular/circle-minus", 206775, 281),
    ("regular/circle-off", 207056, 348),
    ("regular/circle-pause", 207404, 343),
    ("regular/circle-percent", 207747, 335),
    ("regular/circle-person-arms-spread", 208082, 407),
    ("regular/circle-pile", 208489, 433),
    ("regular/circle-play", 208922, 366),
    ("regular/circle-plus", 209288, 305),
    ("regular/circle-pound-sterling", 209593, 346),
    ("regular/circle-power", 209939, 327),
    ("regular/circle-question-mark", 210266, 337),
    ("regular/circle-slash", 210603, 299),
    ("regular/circle-slash-2", 210902, 284),
    ("regular/circle-small", 211186, 256),
    ("regular/circle-speed-lines", 211442, 337),
    ("regular/circle-star", 211779, 590),
    ("regular/circle-stop", 212369, 309),
    ("regular/circle-user", 212678, 358),
    ("regular/circle-user-round", 213036, 345),
    ("regular/circle-x", 213381, 308),
    ("regular/circuit-board", 213689, 425),
    ("regular/citrus", 214114, 433),
    ("regular/clapperboard", 214547, 445),
    ("regular/clef-alto", 214992, 374),
    ("regular/clef-bass", 215366, 368),
    ("regular/clef-treble", 215734, 386),
    ("regular/clipboard", 216120, 368),
    ("regular/clipboard-check", 216488, 398),
    ("regular/clipboard-clock", 216886, 448),
    ("regular/clipboard-copy", 217334, 443),
    ("regular/clipboard-list", 217777, 470),
    ("regular/clipboard-minus", 218247, 392),
    ("regular/clipboard-paste", 218639, 447),
    ("regular/clipboard-pen", 219086, 511),
    ("regular/clipboard-pen-line", 219597, 556),
    ("regular/clipboard-plus", 220153, 418),
    ("regular/clipboard-type", 220571, 447),
    ("regular/clipboard-x", 221018, 429),
    ("regular/clock", 221447, 285),
    ("regular/clock-1", 221732, 285),
    ("regular/clock-10", 222017, 286),
    ("regular/clock-11", 222303, 286),
    ("regular/clock-12", 222589, 281),
    ("regular/clock-2", 222870, 285),
    ("regular/clock-3", 223155, 283),
    ("regular/clock-4", 223438, 285),
    ("regular/clock-5", 223723, 285),
    ("regular/clock-6", 224008, 282),
    ("regular/clock-7", 224290, 286),
    ("regular/clock-8", 224576, 286),
    ("regular/clock-9", 224862, 283),
    ("regular/clock-arrow-down", 225145, 367),
    ("regular/clock-arrow-left", 225512, 366),
    ("regular/clock-arrow-right", 225878, 365),
    ("regular/clock-arrow-up", 226243, 366),
    ("regular/clock-check", 226609, 328),
    ("regular/clock-exclamation-point", 226937, 348),
    ("regular/clock-fading", 227285, 485),
    ("regular/clock-plus", 227770, 360),
    ("regular/closed-caption", 228130, 358),
    ("regular/cloud", 228488, 287),
    ("regular/cloud-backup", 228775, 408),
    ("regular/cloud-check", 229183, 334),
    ("regular/cloud-cog", 229517, 676),
    ("regular/cloud-download", 230193, 349),
    ("regular/cloud-drizzle", 230542, 441),
    ("regular/cloud-exclamation-point", 230983, 346),
    ("regular/cloud-fog", 231329, 343),
    ("regular/cloud-hail", 231672, 447),
    ("regular/cloud-lightning", 232119, 326),
    ("regular/cloud-moon", 232445, 432),
    ("regular/cloud-moon-rain", 232877, 483),
    ("regular/cloud-off", 233360, 400),
    ("regular/cloud-rain", 233760, 367),
    ("regular/cloud-rain-wind", 234127, 374),
    ("regular/cloud-snow", 234501, 453),
    ("regular/cloud-sun", 234954, 454),
    ("regular/cloud-sun-rain", 235408, 503),
    ("regular/cloud-sync", 235911, 459),
    ("regular/cloud-upload", 236370, 347),
    ("regular/cloudy", 236717, 355),
    ("regular/clover", 237072, 522),
    ("regular/club", 237594, 346),
    ("regular/code", 237940, 280),
    ("regular/code-xml", 238220, 309),
    ("regular/coffee", 238529, 395),
    ("regular/cog", 238924, 650),
    ("regular/coins", 239574, 377),
    ("regular/columns-2", 239951, 299),
    ("regular/columns-2-plus-left", 240250, 390),
    ("regular/columns-2-plus-right", 240640, 393),
    ("regular/columns-3", 241033, 323),
    ("regular/columns-3-cog", 241356, 704),
    ("regular/columns-4", 242060, 352),
    ("regular/combine", 242412, 501),
    ("regular/command", 242913, 308),
    ("regular/compass", 243221, 365),
    ("regular/component", 243586, 779),
    ("regular/computer", 244365, 402),
    ("regular/concierge-bell", 244767, 393),
    ("regular/cone", 245160, 326),
    ("regular/construction", 245486, 455),
    ("regular/contact", 245941, 414),
    ("regular/contact-round", 246355, 399),
    ("regular/container", 246754, 523),
    ("regular/contrast", 247277, 296),
    ("regular/cookie", 247573, 639),
    ("regular/cooking-pot", 248212, 422),
    ("regular/copy", 248634, 353),
    ("regular/copy-check", 248987, 384),
    ("regular/copy-minus", 249371, 397),
    ("regular/copy-plus", 249768, 441),
    ("regular/copy-slash", 250209, 397),
    ("regular/copy-x", 250606, 405),
    ("regular/copyleft", 251011, 302),
    ("regular/corner-down-left", 251313, 290),
    ("regular/corner-down-right", 251603, 291),
    ("regular/corner-left-down", 251894, 293),
    ("regular/corner-left-up", 252187, 292),
    ("regular/corner-right-down", 252479, 291),
    ("regular/corner-right-up", 252770, 290),
    ("regular/corner-up-left", 253060, 292),
    ("regular/corner-up-right", 253352, 293),
    ("regular/cpu", 253645, 616),
    ("regular/cpu-ai", 254261, 653),
    ("regular/creative-commons", 254914, 425),
    ("regular/credit-card", 255339, 341),
    ("regular/credit-card-check", 255680, 376),
    ("regular/credit-card-minus", 256056, 372),
    ("regular/credit-card-plus", 256428, 401),
    ("regular/credit-card-reader", 256829, 497),
    ("regular/credit-card-x", 257326, 409),
    ("regular/croissant", 257735, 668),
    ("regular/crop", 258403, 302),
    ("regular/cross", 258705, 436),
    ("regular/crosshair", 259141, 429),
    ("regular/crown", 259570, 478),
    ("regular/cuboid", 260048, 451),
    ("regular/cup-soda", 260499, 410),
    ("regular/cupcake", 260909, 605),
    ("regular/currency", 261514, 424),
    ("regular/cylinder", 261938, 305),
    ("regular/dam", 262243, 570),
    ("regular/database", 262813, 342),
    ("regular/database-arrow-down", 263155, 441),
    ("regular/database-arrow-up", 263596, 442),
    ("regular/database-backup", 264038, 491),
    ("regular/database-check", 264529, 408),
    ("regular/database-cog", 264937, 737),
    ("regular/database-minus", 265674, 399),
    ("regular/database-plus", 266073, 436),
    ("regular/database-search", 266509, 453),
    ("regular/database-x", 266962, 482),
    ("regular/database-zap", 267444, 407),
    ("regular/decimals-arrow-left", 267851, 357),
    ("regular/decimals-arrow-right", 268208, 412),
    ("regular/delete", 268620, 406),
    ("regular/dessert", 269026, 459),
    ("regular/diagram-flow-horizontal", 269485, 520),
    ("regular/diagram-flow-vertical", 270005, 520),
    ("regular/diagram-sankey", 270525, 651),
    ("regular/diameter", 271176, 431),
    ("regular/diamond", 271607, 369),
    ("regular/diamond-minus", 271976, 393),
    ("regular/diamond-percent", 272369, 459),
    ("regular/diamond-plus", 272828, 417),
    ("regular/dice-1", 273245, 308),
    ("regular/dice-2", 273553, 333),
    ("regular/dice-3", 273886, 360),
    ("regular/dice-4", 274246, 385),
    ("regular/dice-5", 274631, 412),
    ("regular/dice-6", 275043, 438),
    ("regular/dices", 275481, 474),
    ("regular/diff", 275955, 295),
    ("regular/disc", 276250, 293),
    ("regular/disc-2", 276543, 320),
    ("regular/disc-3", 276863, 379),
    ("regular/disc-album", 277242, 337),
    ("regular/display-port", 277579, 455),
    ("regular/divide", 278034, 334),
    ("regular/dna", 278368, 637),
    ("regular/dna-off", 279005, 613),
    ("regular/dock", 279618, 323),
    ("regular/dog", 279941, 716),
    ("regular/doghouse", 280657, 451),
    ("regular/dollar-sign", 281108, 303),
    ("regular/dome", 281411, 460),
    ("regular/donut", 281871, 365),
    ("regular/door-closed", 282236, 329),
    ("regular/door-closed-cog", 282565, 690),
    ("regular/door-closed-locked", 283255, 423),
    ("regular/door-closed-package", 283678, 406),
    ("regular/door-open", 284084, 438),
    ("regular/door-stairwell", 284522, 428),
    ("regular/dot", 284950, 256),
    ("regular/download", 285206, 333),
    ("regular/drafting-compass", 285539, 407),
    ("regular/drama", 285946, 602),
    ("regular/drill", 286548, 555),
    ("regular/drone", 287103, 582),
    ("regular/droplet", 287685, 330),
    ("regular/droplet-off", 288015, 445),
    ("regular/droplets", 288460, 479),
    ("regular/drum", 288939, 439),
    ("regular/drumstick", 289378, 394),
    ("regular/dumbbell", 289772, 637),
    ("regular/ear", 290409, 351),
    ("regular/ear-off", 290760, 518),
    ("regular/earbuds", 291278, 495),
    ("regular/earbuds-off", 291773, 553),
    ("regular/earth", 292326, 485),
    ("regular/earth-lock", 292811, 522),
    ("regular/eclipse", 293333, 295),
    ("regular/egg", 293628, 284),
    ("regular/egg-fried", 293912, 408),
    ("regular/egg-off", 294320, 393),
    ("regular/eighth-note", 294713, 304),
    ("regular/eighth-notes", 295017, 365),
    ("regular/eject", 295382, 375),
    ("regular/elevator", 295757, 388),
    ("regular/ellipse", 296145, 266),
    ("regular/ellipsis", 296411, 327),
    ("regular/ellipsis-vertical", 296738, 327),
    ("regular/emirati-dirham", 297065, 359),
    ("regular/engine", 297424, 586),
    ("regular/equal", 298010, 304),
    ("regular/equal-approximately", 298314, 335),
    ("regular/equal-approximately-not", 298649, 377),
    ("regular/equal-not", 299026, 346),
    ("regular/eraser", 299372, 397),
    ("regular/ethernet-port", 299769, 500),
    ("regular/euro", 300269, 365),
    ("regular/ev-charger", 300634, 446),
    ("regular/exclamation-mark", 301080, 272),
    ("regular/expand", 301352, 430),
    ("regular/external-link", 301782, 347),
    ("regular/eye", 302129, 374),
    ("regular/eye-closed", 302503, 398),
    ("regular/eye-dashed", 302901, 754),
    ("regular/eye-off", 303655, 516),
    ("regular/face-angry", 304171, 429),
    ("regular/face-expressionless", 304600, 330),
    ("regular/face-grinning", 304930, 410),
    ("regular/face-neutral", 305340, 330),
    ("regular/face-slightly-frowning", 305670, 342),
    ("regular/face-slightly-smiling", 306012, 351),
    ("regular/face-slightly-smiling-plus", 306363, 415),
    ("regular/factory", 306778, 497),
    ("regular/fan", 307275, 434),
    ("regular/fast-forward", 307709, 394),
    ("regular/faucet", 308103, 672),
    ("regular/feather", 308775, 388),
    ("regular/fence", 309163, 498),
    ("regular/ferris-wheel", 309661, 494),
    ("regular/file", 310155, 387),
    ("regular/file-archive", 310542, 492),
    ("regular/file-axis-3d", 311034, 439),
    ("regular/file-badge", 311473, 544),
    ("regular/file-box", 312017, 645),
    ("regular/file-braces", 312662, 555),
    ("regular/file-braces-corner", 313217, 542),
    ("regular/file-chart-column", 313759, 464),
    ("regular/file-chart-column-increasing", 314223, 464),
    ("regular/file-chart-line", 314687, 427),
    ("regular/file-chart-pie", 315114, 551),
    ("regular/file-check", 315665, 417),
    ("regular/file-check-corner", 316082, 407),
    ("regular/file-clock", 316489, 453),
    ("regular/file-code", 316942, 460),
    ("regular/file-code-corner", 317402, 441),
    ("regular/file-cog", 317843, 751),
    ("regular/file-database", 318594, 504),
    ("regular/file-diff", 319098, 420),
    ("regular/file-digit", 319518, 477),
    ("regular/file-down", 319995, 443),
    ("regular/file-exclamation-point", 320438, 398),
    ("regular/file-headphone", 320836, 484),
    ("regular/file-heart", 321320, 487),
    ("regular/file-image", 321807, 487),
    ("regular/file-input", 322294, 445),
    ("regular/file-key", 322739, 462),
    ("regular/file-lock", 323201, 470),
    ("regular/file-minus", 323671, 411),
    ("regular/file-minus-corner", 324082, 403),
    ("regular/file-music", 324485, 452),
    ("regular/file-output", 324937, 453),
    ("regular/file-pen", 325390, 526),
    ("regular/file-pen-line", 325916, 549),
    ("regular/file-play", 326465, 508),
    ("regular/file-plus", 326973, 437),
    ("regular/file-plus-corner", 327410, 430),
    ("regular/file-question-mark", 327840, 427),
    ("regular/file-scan", 328267, 528),
    ("regular/file-search", 328795, 462),
    ("regular/file-search-corner", 329257, 448),
    ("regular/file-signal", 329705, 495),
    ("regular/file-sliders", 330200, 485),
    ("regular/file-spreadsheet", 330685, 485),
    ("regular/file-stack", 331170, 472),
    ("regular/file-symlink", 331642, 438),
    ("regular/file-terminal", 332080, 442),
    ("regular/file-text", 332522, 461),
    ("regular/file-text-sparkles", 332983, 582),
    ("regular/file-type", 333565, 501),
    ("regular/file-type-corner", 334066, 489),
    ("regular/file-up", 334555, 443),
    ("regular/file-user", 334998, 460),
    ("regular/file-video-camera", 335458, 522),
    ("regular/file-volume", 335980, 601),
    ("regular/file-x", 336581, 448),
    ("regular/file-x-corner", 337029, 428),
    ("regular/files", 337457, 459),
    ("regular/film", 337916, 452),
    ("regular/fingerprint-pattern", 338368, 629),
    ("regular/fire-extinguisher", 338997, 464),
    ("regular/fish", 339461, 678),
    ("regular/fish-off", 340139, 750),
    ("regular/fish-symbol", 340889, 266),
    ("regular/fishing-hook", 341155, 384),
    ("regular/fishing-rod", 341539, 353),
    ("regular/flag", 341892, 383),
    ("regular/flag-off", 342275, 403),
    ("regular/flag-triangle-left", 342678, 303),
    ("regular/flag-triangle-right", 342981, 302),
    ("regular/flame", 343283, 327),
    ("regular/flame-kindling", 343610, 394),
    ("regular/flashlight", 344004, 437),
    ("regular/flashlight-off", 344441, 487),
    ("regular/flask-conical", 344928, 398),
    ("regular/flask-conical-off", 345326, 429),
    ("regular/flask-round", 345755, 314),
    ("regular/flower", 346069, 606),
    ("regular/flower-2", 346675, 518),
    ("regular/focus", 347193, 418),
    ("regular/folder", 347611, 355),
    ("regular/folder-archive", 347966, 452),
    ("regular/folder-bookmark", 348418, 470),
    ("regular/folder-check", 348888, 385),
    ("regular/folder-clock", 349273, 419),
    ("regular/folder-closed", 349692, 380),
    ("regular/folder-code", 350072, 428),
    ("regular/folder-cog", 350500, 698),
    ("regular/folder-dot", 351198, 394),
    ("regular/folder-down", 351592, 411),
    ("regular/folder-git", 352003, 440),
    ("regular/folder-git-2", 352443, 450),
    ("regular/folder-heart", 352893, 466),
    ("regular/folder-input", 353359, 410),
    ("regular/folder-kanban", 353769, 432),
    ("regular/folder-key", 354201, 429),
    ("regular/folder-lock", 354630, 438),
    ("regular/folder-minus", 355068, 379),
    ("regular/folder-network", 355447, 465),
    ("regular/folder-open", 355912, 414),
    ("regular/folder-open-dot", 356326, 452),
    ("regular/folder-output", 356778, 414),
    ("regular/folder-pen", 357192, 487),
    ("regular/folder-plus", 357679, 404),
    ("regular/folder-plus-corner", 358083, 400),
    ("regular/folder-root", 358483, 419),
    ("regular/folder-search", 358902, 411),
    ("regular/folder-search-2", 359313, 430),
    ("regular/folder-symlink", 359743, 405),
    ("regular/folder-sync", 360148, 498),
    ("regular/folder-tree", 360646, 565),
    ("regular/folder-up", 361211, 410),
    ("regular/folder-user", 361621, 421),
    ("regular/folder-users", 362042, 503),
    ("regular/folder-x", 362545, 416),
    ("regular/folders", 362961, 435),
    ("regular/football", 363396, 745),
    ("regular/football-helmet", 364141, 469),
    ("regular/footprints", 364610, 534),
    ("regular/forklift", 365144, 502),
    ("regular/form", 365646, 375),
    ("regular/forward", 366021, 293),
    ("regular/frame", 366314, 388),
    ("regular/fuel", 366702, 413),
    ("regular/fullscreen", 367115, 435),
    ("regular/funnel", 367550, 383),
    ("regular/funnel-plus", 367933, 421),
    ("regular/funnel-x", 368354, 431),
    ("regular/galaxy", 368785, 526),
    ("regular/gallery-horizontal", 369311, 323),
    ("regular/gallery-horizontal-end", 369634, 323),
    ("regular/gallery-thumbnails", 369957, 372),
    ("regular/gallery-vertical", 370329, 323),
    ("regular/gallery-vertical-end", 370652, 323),
    ("regular/gamepad", 370975, 453),
    ("regular/gamepad-2", 371428, 672),
    ("regular/gamepad-directional", 372100, 808),
    ("regular/gap-horizontal", 372908, 432),
    ("regular/gap-vertical", 373340, 432),
    ("regular/gauge", 373772, 292),
    ("regular/gavel", 374064, 396),
    ("regular/gem", 374460, 440),
    ("regular/georgian-lari", 374900, 332),
    ("regular/germ", 375232, 676),
    ("regular/germ-off", 375908, 736),
    ("regular/ghost", 376644, 471),
    ("regular/gift", 377115, 442),
    ("regular/git-branch", 377557, 328),
    ("regular/git-branch-minus", 377885, 354),
    ("regular/git-branch-plus", 378239, 431),
    ("regular/git-commit-horizontal", 378670, 342),
    ("regular/git-commit-vertical", 379012, 305),
    ("regular/git-compare", 379317, 371),
    ("regular/git-compare-arrows", 379688, 431),
    ("regular/git-fork", 380119, 407),
    ("regular/git-graph", 380526, 412),
    ("regular/git-merge", 380938, 328),
    ("regular/git-merge-conflict", 381266, 378),
    ("regular/git-pull-request", 381644, 371),
    ("regular/git-pull-request-arrow", 382015, 384),
    ("regular/git-pull-request-closed", 382399, 403),
    ("regular/git-pull-request-create", 382802, 369),
    ("regular/git-pull-request-create-arrow", 383171, 399),
    ("regular/git-pull-request-draft", 383570, 381),
    ("regular/glass-water", 383951, 395),
    ("regular/glasses", 384346, 435),
    ("regular/globe", 384781, 346),
    ("regular/globe-ban", 385127, 490),
    ("regular/globe-check", 385617, 334),
    ("regular/globe-clock", 385951, 490),
    ("regular/globe-code", 386441, 419),
    ("regular/globe-lock", 386860, 430),
    ("regular/globe-off", 387290, 604),
    ("regular/globe-plus", 387894, 472),
    ("regular/globe-x", 388366, 356),
    ("regular/goal", 388722, 353),
    ("regular/golf-ball", 389075, 392),
    ("regular/gpu", 389467, 429),
    ("regular/graduation-cap", 389896, 427),
    ("regular/grape", 390323, 576),
    ("regular/graph-hub", 390899, 462),
    ("regular/graph-path", 391361, 486),
    ("regular/graph-ring", 391847, 484),
    ("regular/graph-star", 392331, 637),
    ("regular/grid-2x2", 392968, 324),
    ("regular/grid-2x2-check", 393292, 357),
    ("regular/grid-2x2-plus", 393649, 377),
    ("regular/grid-2x2-x", 394026, 388),
    ("regular/grid-3x2", 394414, 348),
    ("regular/grid-3x3", 394762, 372),
    ("regular/grid-3x3-off", 395134, 548),
    ("regular/grid-lines", 395682, 318),
    ("regular/grid-lines-horizontal", 396000, 269),
    ("regular/grid-lines-vertical", 396269, 269),
    ("regular/grip", 396538, 538),
    ("regular/grip-horizontal", 397076, 431),
    ("regular/grip-vertical", 397507, 431),
    ("regular/groceries", 397938, 599),
    ("regular/group", 398537, 492),
    ("regular/guitar", 399029, 621),
    ("regular/guitar-electric", 399650, 663),
    ("regular/half-note", 400313, 281),
    ("regular/ham", 400594, 515),
    ("regular/hamburger", 401109, 488),
    ("regular/hammer", 401597, 498),
    ("regular/hand", 402095, 499),
    ("regular/hand-coins", 402594, 490),
    ("regular/hand-fist", 403084, 612),
    ("regular/hand-grab", 403696, 524),
    ("regular/hand-heart", 404220, 583),
    ("regular/hand-helping", 404803, 419),
    ("regular/hand-metal", 405222, 481),
    ("regular/hand-platter", 405703, 531),
    ("regular/hand-truck", 406234, 540),
    ("regular/handbag", 406774, 375),
    ("regular/handle-bottom-right", 407149, 274),
    ("regular/hands-folded", 407423, 529),
    ("regular/handshake", 407952, 522),
    ("regular/hard-drive", 408474, 475),
    ("regular/hard-drive-download", 408949, 381),
    ("regular/hard-drive-upload", 409330, 381),
    ("regular/hard-hat", 409711, 408),
    ("regular/hash", 410119, 389),
    ("regular/hat-glasses", 410508, 465),
    ("regular/haze", 410973, 449),
    ("regular/hd", 411422, 457),
    ("regular/hdmi-port", 411879, 412),
    ("regular/heading-1", 412291, 322),
    ("regular/heading-2", 412613, 347),
    ("regular/heading-3", 412960, 410),
    ("regular/heading-4", 413370, 359),
    ("regular/heading-5", 413729, 402),
    ("regular/heading-6", 414131, 367),
    ("regular/headphone-off", 414498, 489),
    ("regular/headphones", 414987, 360),
    ("regular/headset", 415347, 407),
    ("regular/heart", 415754, 386),
    ("regular/heart-crack", 416140, 510),
    ("regular/heart-handshake", 416650, 576),
    ("regular/heart-minus", 417226, 423),
    ("regular/heart-off", 417649, 485),
    ("regular/heart-plus", 418134, 445),
    ("regular/heart-pulse", 418579, 443),
    ("regular/heart-x", 419022, 423),
    ("regular/heater", 419445, 556),
    ("regular/helicopter", 420001, 493),
    ("regular/hexagon", 420494, 357),
    ("regular/highlighter", 420851, 331),
    ("regular/hiking-stick", 421182, 594),
    ("regular/hockey-stick", 421776, 561),
    ("regular/hole", 422337, 310),
    ("regular/hop", 422647, 1058),
    ("regular/hop-off", 423705, 992),
    ("regular/hospital", 424697, 459),
    ("regular/hot-air-balloon", 425156, 407),
    ("regular/hotel", 425563, 526),
    ("regular/hourglass", 426089, 448),
    ("regular/hourglass-cog", 426537, 772),
    ("regular/house", 427309, 397),
    ("regular/house-arrow-left", 427706, 459),
    ("regular/house-arrow-right", 428165, 465),
    ("regular/house-cog", 428630, 736),
    ("regular/house-heart", 429366, 455),
    ("regular/house-plug", 429821, 508),
    ("regular/house-plus", 430329, 442),
    ("regular/house-plus-center", 430771, 387),
    ("regular/house-wifi", 431158, 450),
    ("regular/houses", 431608, 595),
    ("regular/ice-cream-bowl", 432203, 409),
    ("regular/ice-cream-cone", 432612, 364),
    ("regular/ice-skate", 432976, 477),
    ("regular/id-card", 433453, 396),
    ("regular/id-card-lanyard", 433849, 438),
    ("regular/image", 434287, 373),
    ("regular/image-down", 434660, 424),
    ("regular/image-exclamation-point", 435084, 441),
    ("regular/image-minus", 435525, 427),
    ("regular/image-off", 435952, 529),
    ("regular/image-play", 436481, 469),
    ("regular/image-plus", 436950, 438),
    ("regular/image-sparkles", 437388, 486),
    ("regular/image-up", 437874, 426),
    ("regular/image-upscale", 438300, 515),
    ("regular/images", 438815, 461),
    ("regular/import", 439276, 365),
    ("regular/inbox", 439641, 401),
    ("regular/indian-rupee", 440042, 317),
    ("regular/infinity", 440359, 297),
    ("regular/info", 440656, 309),
    ("regular/inspection-panel", 440965, 378),
    ("regular/italic", 441343, 347),
    ("regular/iteration-ccw", 441690, 290),
    ("regular/iteration-cw", 441980, 288),
    ("regular/iv-bag", 442268, 507),
    ("regular/jacket", 442775, 527),
    ("regular/japanese-yen", 443302, 322),
    ("regular/joystick", 443624, 392),
    ("regular/kanban", 444016, 293),
    ("regular/kayak", 444309, 498),
    ("regular/kazakh-tenge", 444807, 293),
    ("regular/key", 445100, 371),
    ("regular/key-round", 445471, 467),
    ("regular/key-square", 445938, 554),
    ("regular/keyboard", 446492, 482),
    ("regular/keyboard-music", 446974, 473),
    ("regular/keyboard-off", 447447, 520),
    ("regular/lambda", 447967, 328),
    ("regular/lamp", 448295, 451),
    ("regular/lamp-ceiling", 448746, 401),
    ("regular/lamp-desk", 449147, 565),
    ("regular/lamp-floor", 449712, 378),
    ("regular/lamp-wall-down", 450090, 455),
    ("regular/lamp-wall-up", 450545, 457),
    ("regular/land-plot", 451002, 436),
    ("regular/landmark", 451438, 450),
    ("regular/languages", 451888, 380),
    ("regular/laptop", 452268, 419),
    ("regular/laptop-minimal", 452687, 324),
    ("regular/laptop-minimal-check", 453011, 329),
    ("regular/laser", 453340, 471),
    ("regular/lasso", 453811, 348),
    ("regular/lasso-select", 454159, 610),
    ("regular/layer-arrow-down", 454769, 451),
    ("regular/layer-arrow-up", 455220, 418),
    ("regular/layers", 455638, 525),
    ("regular/layers-2", 456163, 446),
    ("regular/layers-arrow-down", 456609, 499),
    ("regular/layers-arrow-up", 457108, 513),
    ("regular/layers-minus", 457621, 627),
    ("regular/layers-plus", 458248, 557),
    ("regular/layout-arrow-down", 458805, 381),
    ("regular/layout-arrow-right", 459186, 381),
    ("regular/layout-dashboard", 459567, 432),
    ("regular/layout-freeform", 459999, 378),
    ("regular/layout-grid", 460377, 432),
    ("regular/layout-grid-circles", 460809, 384),
    ("regular/layout-grid-plus", 461193, 428),
    ("regular/layout-list", 461621, 423),
    ("regular/layout-panel-left", 462044, 380),
    ("regular/layout-panel-top", 462424, 380),
    ("regular/layout-template", 462804, 380),
    ("regular/leaf", 463184, 426),
    ("regular/leafy-green", 463610, 551),
    ("regular/lectern", 464161, 474),
    ("regular/lens", 464635, 327),
    ("regular/lens-concave", 464962, 347),
    ("regular/lens-convex", 465309, 373),
    ("regular/letter-a", 465682, 309),
    ("regular/letter-b", 465991, 306),
    ("regular/letter-c", 466297, 265),
    ("regular/letter-d", 466562, 317),
    ("regular/letter-e", 466879, 302),
    ("regular/letter-f", 467181, 285),
    ("regular/letter-g", 467466, 317),
    ("regular/letter-h", 467783, 294),
    ("regular/letter-i", 468077, 245),
    ("regular/letter-j", 468322, 260),
    ("regular/letter-k", 468582, 297),
    ("regular/letter-l", 468879, 261),
    ("regular/letter-m", 469140, 337),
    ("regular/letter-n", 469477, 308),
    ("regular/letter-o", 469785, 256),
    ("regular/letter-p", 470041, 277),
    ("regular/letter-q", 470318, 283),
    ("regular/letter-r", 470601, 304),
    ("regular/letter-s", 470905, 277),
    ("regular/letter-spacing", 471182, 355),
    ("regular/letter-t", 471537, 269),
    ("regular/letter-u", 471806, 261),
    ("regular/letter-v", 472067, 278),
    ("regular/letter-w", 472345, 349),
    ("regular/letter-x", 472694, 274),
    ("regular/letter-y", 472968, 274),
    ("regular/letter-z", 473242, 302),
    ("regular/letters", 473544, 443),
    ("regular/library", 473987, 320),
    ("regular/library-big", 474307, 424),
    ("regular/life-buoy", 474731, 445),
    ("regular/ligature", 475176, 362),
    ("regular/lightbulb", 475538, 386),
    ("regular/lightbulb-off", 475924, 429),
    ("regular/lighthouse", 476353, 611),
    ("regular/line-dot-bottom-vertical", 476964, 281),
    ("regular/line-dot-left-horizontal", 477245, 280),
    ("regular/line-dot-right-horizontal", 477525, 281),
    ("regular/line-dot-top-vertical", 477806, 280),
    ("regular/line-height", 478086, 355),
    ("regular/line-squiggle", 478441, 317),
    ("regular/line-style", 478758, 365),
    ("regular/link", 479123, 399),
    ("regular/link-broken", 479522, 469),
    ("regular/link-horizontal", 479991, 345),
    ("regular/link-horizontal-broken", 480336, 285),
    ("regular/link-horizontal-off", 480621, 381),
    ("regular/link-interlocked", 481002, 368),
    ("regular/link-off", 481370, 477),
    ("regular/list", 481847, 371),
    ("regular/list-check", 482218, 325),
    ("regular/list-checks", 482543, 353),
    ("regular/list-chevrons-down-up", 482896, 352),
    ("regular/list-chevrons-up-down", 483248, 352),
    ("regular/list-clock", 483600, 372),
    ("regular/list-collapse", 483972, 357),
    ("regular/list-end", 484329, 366),
    ("regular/list-filter", 484695, 293),
    ("regular/list-filter-plus", 484988, 341),
    ("regular/list-indent-decrease", 485329, 326),
    ("regular/list-indent-increase", 485655, 326),
    ("regular/list-minus", 485981, 320),
    ("regular/list-music", 486301, 355),
    ("regular/list-ordered", 486656, 418),
    ("regular/list-plus", 487074, 344),
    ("regular/list-restart", 487418, 410),
    ("regular/list-sort-ascending", 487828, 293),
    ("regular/list-sort-descending", 488121, 293),
    ("regular/list-start", 488414, 365),
    ("regular/list-todo", 488779, 376),
    ("regular/list-tree", 489155, 372),
    ("regular/list-video", 489527, 406),
    ("regular/list-x", 489933, 354),
    ("regular/list-x-corner", 490287, 349),
    ("regular/loader", 490636, 454),
    ("regular/loader-circle", 491090, 264),
    ("regular/loader-pinwheel", 491354, 425),
    ("regular/locate", 491779, 428),
    ("regular/locate-fixed", 492207, 464),
    ("regular/locate-off", 492671, 439),
    ("regular/lock", 493110, 323),
    ("regular/lock-keyhole", 493433, 352),
    ("regular/lock-keyhole-open", 493785, 354),
    ("regular/lock-open", 494139, 322),
    ("regular/log-in", 494461, 334),
    ("regular/log-out", 494795, 332),
    ("regular/logs", 495127, 436),
    ("regular/lollipop", 495563, 353),
    ("regular/luggage", 495916, 459),
    ("regular/magnet", 496375, 504),
    ("regular/mail", 496879, 330),
    ("regular/mail-badge", 497209, 523),
    ("regular/mail-check", 497732, 383),
    ("regular/mail-clock", 498115, 439),
    ("regular/mail-dot", 498554, 392),
    ("regular/mail-exclamation-point", 498946, 409),
    ("regular/mail-minus", 499355, 377),
    ("regular/mail-open", 499732, 397),
    ("regular/mail-pen", 500129, 500),
    ("regular/mail-plus", 500629, 402),
    ("regular/mail-question-mark", 501031, 451),
    ("regular/mail-search", 501482, 474),
    ("regular/mail-send", 501956, 493),
    ("regular/mail-x", 502449, 420),
    ("regular/mailbox", 502869, 450),
    ("regular/mails", 503319, 408),
    ("regular/mango", 503727, 344),
    ("regular/map", 504071, 531),
    ("regular/map-minus", 504602, 505),
    ("regular/map-pin", 505107, 373),
    ("regular/map-pin-check", 505480, 434),
    ("regular/map-pin-check-inside", 505914, 367),
    ("regular/map-pin-house", 506281, 489),
    ("regular/map-pin-minus", 506770, 425),
    ("regular/map-pin-minus-inside", 507195, 361),
    ("regular/map-pin-off", 507556, 549),
    ("regular/map-pin-pen", 508105, 476),
    ("regular/map-pin-plus", 508581, 442),
    ("regular/map-pin-plus-inside", 509023, 385),
    ("regular/map-pin-search", 509408, 437),
    ("regular/map-pin-x", 509845, 445),
    ("regular/map-pin-x-inside", 510290, 396),
    ("regular/map-pinned", 510686, 530),
    ("regular/map-plus", 511216, 530),
    ("regular/margin", 511746, 370),
    ("regular/margin-bottom", 512116, 297),
    ("regular/margin-horizontal", 512413, 321),
    ("regular/margin-left", 512734, 296),
    ("regular/margin-right", 513030, 297),
    ("regular/margin-top", 513327, 296),
    ("regular/margin-vertical", 513623, 321),
    ("regular/mars", 513944, 314),
    ("regular/mars-stroke", 514258, 339),
    ("regular/martini", 514597, 361),
    ("regular/maximize", 514958, 382),
    ("regular/maximize-2", 515340, 325),
    ("regular/medal", 515665, 503),
    ("regular/megaphone", 516168, 446),
    ("regular/megaphone-off", 516614, 498),
    ("regular/memory-stick", 517112, 533),
    ("regular/menu", 517645, 294),
    ("regular/merge", 517939, 330),
    ("regular/message-circle", 518269, 360),
    ("regular/message-circle-check", 518629, 395),
    ("regular/message-circle-code", 519024, 421),
    ("regular/message-circle-dashed", 519445, 627),
    ("regular/message-circle-dashed-check", 520072, 662),
    ("regular/message-circle-exclamation-point", 520734, 411),
    ("regular/message-circle-heart", 521145, 484),
    ("regular/message-circle-more", 521629, 440),
    ("regular/message-circle-off", 522069, 461),
    ("regular/message-circle-plus", 522530, 408),
    ("regular/message-circle-question-mark", 522938, 440),
    ("regular/message-circle-reply", 523378, 431),
    ("regular/message-circle-text", 523809, 421),
    ("regular/message-circle-x", 524230, 411),
    ("regular/message-square", 524641, 352),
    ("regular/message-square-check", 524993, 380),
    ("regular/message-square-code", 525373, 413),
    ("regular/message-square-dashed", 525786, 545),
    ("regular/message-square-diff", 526331, 425),
    ("regular/message-square-dot", 526756, 378),
    ("regular/message-square-exclamation-point", 527134, 403),
    ("regular/message-square-heart", 527537, 564),
    ("regular/message-square-lock", 528101, 436),
    ("regular/message-square-more", 528537, 432),
    ("regular/message-square-off", 528969, 402),
    ("regular/message-square-plus", 529371, 400),
    ("regular/message-square-quote", 529771, 434),
    ("regular/message-square-reply", 530205, 422),
    ("regular/message-square-share", 530627, 391),
    ("regular/message-square-text", 531018, 424),
    ("regular/message-square-x", 531442, 411),
    ("regular/messages-circle", 531853, 500),
    ("regular/messages-square", 532353, 471),
    ("regular/metronome", 532824, 441),
    ("regular/mic", 533265, 341),
    ("regular/mic-audio-lines", 533606, 475),
    ("regular/mic-off", 534081, 457),
    ("regular/mic-signal", 534538, 488),
    ("regular/mic-vocal", 535026, 450),
    ("regular/microchip", 535476, 493),
    ("regular/microscope", 535969, 447),
    ("regular/microwave", 536416, 399),
    ("regular/midi-port", 536815, 455),
    ("regular/milestone", 537270, 415),
    ("regular/milk", 537685, 475),
    ("regular/milk-off", 538160, 520),
    ("regular/minimize", 538680, 382),
    ("regular/minimize-2", 539062, 327),
    ("regular/minus", 539389, 245),
    ("regular/mirror-rectangular", 539634, 326),
    ("regular/mirror-round", 539960, 367),
    ("regular/monitor", 540327, 361),
    ("regular/monitor-activity", 540688, 465),
    ("regular/monitor-check", 541153, 353),
    ("regular/monitor-cloud", 541506, 381),
    ("regular/monitor-cog", 541887, 689),
    ("regular/monitor-dot", 542576, 386),
    ("regular/monitor-down", 542962, 379),
    ("regular/monitor-off", 543341, 425),
    ("regular/monitor-pause", 543766, 373),
    ("regular/monitor-pc", 544139, 457),
    ("regular/monitor-play", 544596, 442),
    ("regular/monitor-smartphone", 545038, 393),
    ("regular/monitor-speaker", 545431, 418),
    ("regular/monitor-stop", 545849, 375),
    ("regular/monitor-up", 546224, 378),
    ("regular/monitor-x", 546602, 384),
    ("regular/moon", 546986, 347),
    ("regular/moon-star", 547333, 395),
    ("regular/mop", 547728, 454),
    ("regular/mop-sparkles", 548182, 629),
    ("regular/moped", 548811, 476),
    ("regular/mosque", 549287, 575),
    ("regular/motorbike", 549862, 465),
    ("regular/mound-shovel", 550327, 535),
    ("regular/mountain", 550862, 257),
    ("regular/mountain-snow", 551119, 329),
    ("regular/mouse", 551448, 298),
    ("regular/mouse-left", 551746, 348),
    ("regular/mouse-off", 552094, 393),
    ("regular/mouse-pointer", 552487, 381),
    ("regular/mouse-pointer-2", 552868, 343),
    ("regular/mouse-pointer-2-off", 553211, 432),
    ("regular/mouse-pointer-ban", 553643, 434),
    ("regular/mouse-pointer-click", 554077, 480),
    ("regular/mouse-right", 554557, 350),
    ("regular/mouth", 554907, 512),
    ("regular/mouth-off", 555419, 602),
    ("regular/move", 556021, 389),
    ("regular/move-3d", 556410, 333),
    ("regular/move-diagonal", 556743, 301),
    ("regular/move-diagonal-2", 557044, 301),
    ("regular/move-down", 557345, 275),
    ("regular/move-down-left", 557620, 275),
    ("regular/move-down-right", 557895, 275),
    ("regular/move-horizontal", 558170, 304),
    ("regular/move-left", 558474, 274),
    ("regular/move-right", 558748, 275),
    ("regular/move-up", 559023, 274),
    ("regular/move-up-left", 559297, 273),
    ("regular/move-up-right", 559570, 273),
    ("regular/move-vertical", 559843, 304),
    ("regular/navigation", 560147, 344),
    ("regular/navigation-off", 560491, 435),
    ("regular/navigation-vertical", 560926, 342),
    ("regular/navigation-vertical-off", 561268, 419),
    ("regular/nepali-rupee", 561687, 345),
    ("regular/network", 562032, 462),
    ("regular/newspaper", 562494, 432),
    ("regular/nfc", 562926, 422),
    ("regular/nigerian-naira", 563348, 358),
    ("regular/non-binary", 563706, 335),
    ("regular/notebook", 564041, 394),
    ("regular/notebook-dot", 564435, 459),
    ("regular/notebook-pen", 564894, 537),
    ("regular/notebook-tabs", 565431, 468),
    ("regular/notebook-text", 565899, 448),
    ("regular/notepad-text", 566347, 417),
    ("regular/notepad-text-dashed", 566764, 601),
    ("regular/numbers", 567365, 456),
    ("regular/nut", 567821, 660),
    ("regular/nut-off", 568481, 723),
    ("regular/octagon", 569204, 471),
    ("regular/octagon-exclamation-point", 569675, 525),
    ("regular/octagon-minus", 570200, 495),
    ("regular/octagon-pause", 570695, 521),
    ("regular/octagon-x", 571216, 522),
    ("regular/omega", 571738, 358),
    ("regular/opacity", 572096, 569),
    ("regular/option", 572665, 324),
    ("regular/orbit", 572989, 435),
    ("regular/origami", 573424, 561),
    ("regular/package", 573985, 462),
    ("regular/package-2", 574447, 438),
    ("regular/package-arrow-bend-up-left", 574885, 497),
    ("regular/package-check", 575382, 487),
    ("regular/package-minus", 575869, 478),
    ("regular/package-open", 576347, 660),
    ("regular/package-pen", 577007, 581),
    ("regular/package-plus", 577588, 507),
    ("regular/package-question-mark", 578095, 547),
    ("regular/package-search", 578642, 532),
    ("regular/package-x", 579174, 515),
    ("regular/paint-bucket", 579689, 638),
    ("regular/paint-gun", 580327, 751),
    ("regular/paint-roller", 581078, 401),
    ("regular/paintbrush", 581479, 638),
    ("regular/paintbrush-vertical", 582117, 461),
    ("regular/palette", 582578, 588),
    ("regular/panda", 583166, 567),
    ("regular/panel-bottom", 583733, 299),
    ("regular/panel-bottom-close", 584032, 329),
    ("regular/panel-bottom-dashed", 584361, 372),
    ("regular/panel-bottom-open", 584733, 329),
    ("regular/panel-left", 585062, 298),
    ("regular/panel-left-close", 585360, 329),
    ("regular/panel-left-dashed", 585689, 368),
    ("regular/panel-left-open", 586057, 328),
    ("regular/panel-left-right-dashed", 586385, 472),
    ("regular/panel-right", 586857, 299),
    ("regular/panel-right-close", 587156, 328),
    ("regular/panel-right-dashed", 587484, 372),
    ("regular/panel-right-open", 587856, 330),
    ("regular/panel-top", 588186, 298),
    ("regular/panel-top-bottom-dashed", 588484, 466),
    ("regular/panel-top-close", 588950, 328),
    ("regular/panel-top-dashed", 589278, 368),
    ("regular/panel-top-open", 589646, 329),
    ("regular/panels-left-bottom", 589975, 323),
    ("regular/panels-right-bottom", 590298, 324),
    ("regular/panels-top-left", 590622, 322),
    ("regular/paper-bag", 590944, 515),
    ("regular/paperclip", 591459, 357),
    ("regular/parasol", 591816, 405),
    ("regular/parentheses", 592221, 297),
    ("regular/park", 592518, 551),
    ("regular/parking-meter", 593069, 434),
    ("regular/party-popper", 593503, 736),
    ("regular/pause", 594239, 327),
    ("regular/paw-print", 594566, 434),
    ("regular/pc-case", 595000, 348),
    ("regular/pen", 595348, 365),
    ("regular/pen-line", 595713, 390),
    ("regular/pen-off", 596103, 447),
    ("regular/pen-tool", 596550, 618),
    ("regular/pencil", 597168, 391),
    ("regular/pencil-line", 597559, 416),
    ("regular/pencil-off", 597975, 473),
    ("regular/pencil-ruler", 598448, 619),
    ("regular/pencil-sparkles", 599067, 557),
    ("regular/pentagon", 599624, 375),
    ("regular/percent", 599999, 344),
    ("regular/perfume-bottle", 600343, 603),
    ("regular/person", 600946, 430),
    ("regular/person-arms-spread", 601376, 423),
    ("regular/person-cycling", 601799, 510),
    ("regular/person-ellipse", 602309, 558),
    ("regular/person-height", 602867, 555),
    ("regular/person-running", 603422, 529),
    ("regular/person-sitting", 603951, 403),
    ("regular/person-swimming", 604354, 486),
    ("regular/person-walking", 604840, 580),
    ("regular/person-walking-cane", 605420, 573),
    ("regular/person-walking-stick", 605993, 608),
    ("regular/person-wheelchair", 606601, 430),
    ("regular/person-wheelchair-mobility", 607031, 512),
    ("regular/persons-holding-hands", 607543, 616),
    ("regular/phi", 608159, 281),
    ("regular/philippine-peso", 608440, 326),
    ("regular/phone", 608766, 450),
    ("regular/phone-call", 609216, 522),
    ("regular/phone-forwarded", 609738, 504),
    ("regular/phone-incoming", 610242, 502),
    ("regular/phone-log", 610744, 521),
    ("regular/phone-missed", 611265, 502),
    ("regular/phone-off", 611767, 548),
    ("regular/phone-outgoing", 612315, 503),
    ("regular/pi", 612818, 343),
    ("regular/piano", 613161, 463),
    ("regular/pickaxe", 613624, 680),
    ("regular/picture-in-picture", 614304, 408),
    ("regular/picture-in-picture-2", 614712, 348),
    ("regular/piggy-bank", 615060, 508),
    ("regular/pilcrow", 615568, 317),
    ("regular/pilcrow-left", 615885, 366),
    ("regular/pilcrow-right", 616251, 366),
    ("regular/pill", 616617, 329),
    ("regular/pill-bottle", 616946, 387),
    ("regular/pin", 617333, 464),
    ("regular/pin-off", 617797, 424),
    ("regular/pipette", 618221, 476),
    ("regular/pizza", 618697, 523),
    ("regular/plane", 619220, 433),
    ("regular/plane-landing", 619653, 516),
    ("regular/plane-off", 620169, 508),
    ("regular/plane-takeoff", 620677, 506),
    ("regular/plant-pot", 621183, 460),
    ("regular/play", 621643, 319),
    ("regular/play-off", 621962, 376),
    ("regular/playing-card", 622338, 399),
    ("regular/playing-cards", 622737, 461),
    ("regular/playing-cards-fan", 623198, 557),
    ("regular/plug", 623755, 379),
    ("regular/plug-2", 624134, 360),
    ("regular/plug-zap", 624494, 430),
    ("regular/plus", 624924, 270),
    ("regular/pocket-knife", 625194, 460),
    ("regular/podium", 625654, 424),
    ("regular/pointer", 626078, 538),
    ("regular/pointer-off", 626616, 551),
    ("regular/popcorn", 627167, 472),
    ("regular/popsicle", 627639, 354),
    ("regular/pound-sterling", 627993, 313),
    ("regular/power", 628306, 290),
    ("regular/power-off", 628596, 367),
    ("regular/presentation", 628963, 331),
    ("regular/printer", 629294, 421),
    ("regular/printer-3d", 629715, 558),
    ("regular/printer-check", 630273, 459),
    ("regular/printer-x", 630732, 480),
    ("regular/projector", 631212, 451),
    ("regular/proportions", 631663, 339),
    ("regular/puzzle", 632002, 698),
    ("regular/pyramid", 632700, 372),
    ("regular/qr-code", 633072, 644),
    ("regular/question-mark", 633716, 307),
    ("regular/quote", 634023, 505),
    ("regular/rabbit", 634528, 520),
    ("regular/radar", 635048, 544),
    ("regular/radiation", 635592, 588),
    ("regular/radical", 636180, 332),
    ("regular/radio", 636512, 454),
    ("regular/radio-off", 636966, 505),
    ("regular/radio-receiver", 637471, 349),
    ("regular/radio-tower", 637820, 504),
    ("regular/radius", 638324, 382),
    ("regular/rainbow", 638706, 334),
    ("regular/rat", 639040, 523),
    ("regular/ratio", 639563, 328),
    ("regular/receipt", 639891, 756),
    ("regular/receipt-cent", 640647, 784),
    ("regular/receipt-euro", 641431, 783),
    ("regular/receipt-indian-rupee", 642214, 762),
    ("regular/receipt-japanese-yen", 642976, 776),
    ("regular/receipt-pound-sterling", 643752, 763),
    ("regular/receipt-russian-ruble", 644515, 742),
    ("regular/receipt-swiss-franc", 645257, 750),
    ("regular/receipt-text", 646007, 748),
    ("regular/receipt-turkish-lira", 646755, 739),
    ("regular/rectangle-circle", 647494, 314),
    ("regular/rectangle-ellipsis", 647808, 354),
    ("regular/rectangle-goggles", 648162, 375),
    ("regular/rectangle-horizontal", 648537, 274),
    ("regular/rectangle-horizontal-play", 648811, 388),
    ("regular/rectangle-horizontal-plus", 649199, 322),
    ("regular/rectangle-vertical", 649521, 274),
    ("regular/rectangle-vertical-arrow-down", 649795, 337),
    ("regular/recycle", 650132, 642),
    ("regular/redo", 650774, 305),
    ("regular/redo-2", 651079, 322),
    ("regular/redo-dot", 651401, 341),
    ("regular/refresh-ccw", 651742, 407),
    ("regular/refresh-ccw-dot", 652149, 443),
    ("regular/refresh-cw", 652592, 408),
    ("regular/refresh-cw-off", 653000, 543),
    ("regular/refrigerator", 653543, 354),
    ("regular/regex", 653897, 399),
    ("regular/remove-formatting", 654296, 353),
    ("regular/repeat", 654649, 363),
    ("regular/repeat-1", 655012, 390),
    ("regular/repeat-2", 655402, 362),
    ("regular/repeat-off", 655764, 479),
    ("regular/replace", 656243, 487),
    ("regular/replace-all", 656730, 593),
    ("regular/reply", 657323, 292),
    ("regular/reply-all", 657615, 323),
    ("regular/rewind", 657938, 396),
    ("regular/ribbon", 658334, 663),
    ("regular/road", 658997, 407),
    ("regular/robot-arm", 659404, 473),
    ("regular/robot-vacuum", 659877, 450),
    ("regular/rocket", 660327, 545),
    ("regular/rocking-chair", 660872, 382),
    ("regular/roller-coaster", 661254, 452),
    ("regular/rose", 661706, 525),
    ("regular/rotate-3d", 662231, 371),
    ("regular/rotate-ccw", 662602, 311),
    ("regular/rotate-ccw-clock", 662913, 339),
    ("regular/rotate-ccw-key", 663252, 395),
    ("regular/rotate-ccw-square", 663647, 364),
    ("regular/rotate-cw", 664011, 313),
    ("regular/rotate-cw-clock", 664324, 337),
    ("regular/rotate-cw-fading-clock", 664661, 605),
    ("regular/rotate-cw-square", 665266, 363),
    ("regular/route", 665629, 350),
    ("regular/route-arrow-right", 665979, 345),
    ("regular/route-off", 666324, 485),
    ("regular/router", 666809, 446),
    ("regular/rows-2", 667255, 299),
    ("regular/rows-2-plus-bottom", 667554, 393),
    ("regular/rows-2-plus-top", 667947, 389),
    ("regular/rows-3", 668336, 323),
    ("regular/rows-4", 668659, 352),
    ("regular/rss", 669011, 330),
    ("regular/rugby-ball", 669341, 525),
    ("regular/ruler", 669866, 478),
    ("regular/ruler-dimension-line", 670344, 448),
    ("regular/russian-ruble", 670792, 300),
    ("regular/sailboat", 671092, 427),
    ("regular/salad", 671519, 560),
    ("regular/sandwich", 672079, 518),
    ("regular/satellite", 672597, 684),
    ("regular/satellite-dish", 673281, 450),
    ("regular/saudi-riyal", 673731, 390),
    ("regular/save", 674121, 432),
    ("regular/save-all", 674553, 490),
    ("regular/save-check", 675043, 459),
    ("regular/save-off", 675502, 489),
    ("regular/save-pen", 675991, 550),
    ("regular/save-plus", 676541, 458),
    ("regular/scale", 676999, 412),
    ("regular/scale-3d", 677411, 367),
    ("regular/scaling", 677778, 376),
    ("regular/scan", 678154, 382),
    ("regular/scan-barcode", 678536, 456),
    ("regular/scan-box", 678992, 639),
    ("regular/scan-eye", 679631, 526),
    ("regular/scan-face", 680157, 473),
    ("regular/scan-heart", 680630, 483),
    ("regular/scan-line", 681113, 407),
    ("regular/scan-qr-code", 681520, 526),
    ("regular/scan-search", 682046, 449),
    ("regular/scan-square", 682495, 434),
    ("regular/scan-text", 682929, 454),
    ("regular/school", 683383, 522),
    ("regular/scissors", 683905, 388),
    ("regular/scissors-line-dashed", 684293, 438),
    ("regular/scooter", 684731, 422),
    ("regular/scratch-blocks", 685153, 625),
    ("regular/screen-share", 685778, 396),
    ("regular/screen-share-off", 686174, 396),
    ("regular/screw", 686570, 665),
    ("regular/screwdriver", 687235, 694),
    ("regular/scroll", 687929, 384),
    ("regular/scroll-text", 688313, 435),
    ("regular/search", 688748, 289),
    ("regular/search-check", 689037, 317),
    ("regular/search-code", 689354, 358),
    ("regular/search-exclamation-point", 689712, 338),
    ("regular/search-slash", 690050, 317),
    ("regular/search-sparkles", 690367, 396),
    ("regular/search-x", 690763, 346),
    ("regular/section", 691109, 344),
    ("regular/send", 691453, 381),
    ("regular/send-horizontal", 691834, 366),
    ("regular/send-to-back", 692200, 406),
    ("regular/separator-horizontal", 692606, 305),
    ("regular/separator-vertical", 692911, 305),
    ("regular/server", 693216, 429),
    ("regular/server-cog", 693645, 821),
    ("regular/server-crash", 694466, 485),
    ("regular/server-nas", 694951, 401),
    ("regular/server-off", 695352, 506),
    ("regular/server-plus", 695858, 472),
    ("regular/settings", 696330, 600),
    ("regular/settings-2", 696930, 340),
    ("regular/shapes", 697270, 420),
    ("regular/share", 697690, 333),
    ("regular/share-2", 698023, 435),
    ("regular/sheet", 698458, 449),
    ("regular/shell", 698907, 366),
    ("regular/shelving-unit", 699273, 459),
    ("regular/shield", 699732, 399),
    ("regular/shield-ban", 700131, 440),
    ("regular/shield-check", 700571, 429),
    ("regular/shield-cog", 701000, 760),
    ("regular/shield-cog-corner", 701760, 731),
    ("regular/shield-ellipsis", 702491, 479),
    ("regular/shield-exclamation-point", 702970, 450),
    ("regular/shield-half", 703420, 424),
    ("regular/shield-house", 703844, 516),
    ("regular/shield-keyhole", 704360, 460),
    ("regular/shield-lock", 704820, 465),
    ("regular/shield-minus", 705285, 423),
    ("regular/shield-off", 705708, 489),
    ("regular/shield-plus", 706197, 447),
    ("regular/shield-question-mark", 706644, 479),
    ("regular/shield-user", 707123, 485),
    ("regular/shield-x", 707608, 458),
    ("regular/ship", 708066, 563),
    ("regular/ship-cargo", 708629, 646),
    ("regular/ship-wheel", 709275, 534),
    ("regular/shirt", 709809, 413),
    ("regular/shopping-bag", 710222, 437),
    ("regular/shopping-basket", 710659, 456),
    ("regular/shopping-cart", 711115, 473),
    ("regular/shopping-cart-minus", 711588, 498),
    ("regular/shopping-cart-plus", 712086, 522),
    ("regular/shovel", 712608, 553),
    ("regular/shower-head", 713161, 511),
    ("regular/shredder", 713672, 485),
    ("regular/shrimp", 714157, 548),
    ("regular/shrimp-off", 714705, 636),
    ("regular/shrink", 715341, 395),
    ("regular/shrub", 715736, 392),
    ("regular/shuffle", 716128, 461),
    ("regular/shuttlecock", 716589, 522),
    ("regular/sigma", 717111, 343),
    ("regular/signal", 717454, 347),
    ("regular/signal-high", 717801, 322),
    ("regular/signal-low", 718123, 271),
    ("regular/signal-medium", 718394, 297),
    ("regular/signal-zero", 718691, 246),
    ("regular/signature", 718937, 429),
    ("regular/signpost", 719366, 475),
    ("regular/signpost-big", 719841, 355),
    ("regular/siren", 720196, 515),
    ("regular/siren-off", 720711, 565),
    ("regular/sixteenth-notes", 721276, 393),
    ("regular/skip-back", 721669, 349),
    ("regular/skip-forward", 722018, 347),
    ("regular/skull", 722365, 437),
    ("regular/slash", 722802, 247),
    ("regular/slice", 723049, 327),
    ("regular/sliders-horizontal", 723376, 443),
    ("regular/sliders-vertical", 723819, 443),
    ("regular/smartphone", 724262, 308),
    ("regular/smartphone-charging", 724570, 324),
    ("regular/smartphone-nfc", 724894, 429),
    ("regular/smartphone-user-round", 725323, 392),
    ("regular/snail", 725715, 440),
    ("regular/snowflake", 726155, 620),
    ("regular/soap-dispenser-droplet", 726775, 546),
    ("regular/sofa", 727321, 478),
    ("regular/solar-panel", 727799, 530),
    ("regular/soup", 728329, 670),
    ("regular/space", 728999, 279),
    ("regular/spade", 729278, 415),
    ("regular/sparkle", 729693, 499),
    ("regular/sparkles", 730192, 583),
    ("regular/speaker", 730775, 363),
    ("regular/speech", 731138, 460),
    ("regular/spell-check", 731598, 320),
    ("regular/spell-check-2", 731918, 418),
    ("regular/spline", 732336, 329),
    ("regular/spline-pointer", 732665, 475),
    ("regular/split", 733140, 351),
    ("regular/spool", 733491, 451),
    ("regular/sport-shoe", 733942, 454),
    ("regular/spotlight", 734396, 492),
    ("regular/spray-can", 734888, 578),
    ("regular/sprout", 735466, 412),
    ("regular/square", 735878, 274),
    ("regular/square-activity", 736152, 316),
    ("regular/square-arrow-down", 736468, 328),
    ("regular/square-arrow-down-enter", 736796, 363),
    ("regular/square-arrow-down-exit", 737159, 373),
    ("regular/square-arrow-down-left", 737532, 327),
    ("regular/square-arrow-down-left-enter", 737859, 352),
    ("regular/square-arrow-down-left-exit", 738211, 346),
    ("regular/square-arrow-down-right", 738557, 327),
    ("regular/square-arrow-down-right-enter", 738884, 350),
    ("regular/square-arrow-down-right-exit", 739234, 349),
    ("regular/square-arrow-left", 739583, 329),
    ("regular/square-arrow-left-enter", 739912, 366),
    ("regular/square-arrow-left-exit", 740278, 370),
    ("regular/square-arrow-right", 740648, 329),
    ("regular/square-arrow-right-enter", 740977, 365),
    ("regular/square-arrow-right-exit", 741342, 374),
    ("regular/square-arrow-up", 741716, 330),
    ("regular/square-arrow-up-enter", 742046, 368),
    ("regular/square-arrow-up-exit", 742414, 371),
    ("regular/square-arrow-up-left", 742785, 327),
    ("regular/square-arrow-up-left-enter", 743112, 356),
    ("regular/square-arrow-up-left-exit", 743468, 344),
    ("regular/square-arrow-up-right", 743812, 327),
    ("regular/square-arrow-up-right-enter", 744139, 354),
    ("regular/square-arrow-up-right-exit", 744493, 345),
    ("regular/square-asterisk", 744838, 354),
    ("regular/square-axis-dashed-horizontal", 745192, 435),
    ("regular/square-axis-dashed-vertical", 745627, 432),
    ("regular/square-axis-horizontal", 746059, 359),
    ("regular/square-axis-vertical", 746418, 359),
    ("regular/square-bookmark", 746777, 389),
    ("regular/square-bottom-dashed-scissors", 747166, 535),
    ("regular/square-chart-gantt", 747701, 346),
    ("regular/square-check", 748047, 309),
    ("regular/square-check-big", 748356, 334),
    ("regular/square-chevron-down", 748690, 305),
    ("regular/square-chevron-left", 748995, 305),
    ("regular/square-chevron-right", 749300, 304),
    ("regular/square-chevron-up", 749604, 304),
    ("regular/square-chevrons-down", 749908, 333),
    ("regular/square-chevrons-left", 750241, 334),
    ("regular/square-chevrons-right", 750575, 335),
    ("regular/square-chevrons-up", 750910, 336),
    ("regular/square-code", 751246, 335),
    ("regular/square-dashed", 751581, 556),
    ("regular/square-dashed-bottom", 752137, 355),
    ("regular/square-dashed-bottom-code", 752492, 426),
    ("regular/square-dashed-kanban", 752918, 627),
    ("regular/square-dashed-mouse-pointer", 753545, 615),
    ("regular/square-dashed-plus", 754160, 604),
    ("regular/square-dashed-search", 754764, 540),
    ("regular/square-dashed-text", 755304, 628),
    ("regular/square-dashed-top-solid", 755932, 490),
    ("regular/square-dashed-x", 756422, 607),
    ("regular/square-dashed-x-corner", 757029, 523),
    ("regular/square-dimensions", 757552, 328),
    ("regular/square-divide", 757880, 410),
    ("regular/square-dot", 758290, 310),
    ("regular/square-equal", 758600, 324),
    ("regular/square-exclamation-point", 758924, 364),
    ("regular/square-function", 759288, 368),
    ("regular/square-kanban", 759656, 345),
    ("regular/square-kanban-plus", 760001, 428),
    ("regular/square-letter-a", 760429, 358),
    ("regular/square-letter-b", 760787, 433),
    ("regular/square-letter-c", 761220, 318),
    ("regular/square-letter-d", 761538, 366),
    ("regular/square-letter-e", 761904, 361),
    ("regular/square-letter-f", 762265, 344),
    ("regular/square-letter-g", 762609, 348),
    ("regular/square-letter-h", 762957, 347),
    ("regular/square-letter-i", 763304, 299),
    ("regular/square-letter-j", 763603, 317),
    ("regular/square-letter-k", 763920, 351),
    ("regular/square-letter-l", 764271, 318),
    ("regular/square-letter-m", 764589, 378),
    ("regular/square-letter-n", 764967, 364),
    ("regular/square-letter-o", 765331, 310),
    ("regular/square-letter-p", 765641, 335),
    ("regular/square-letter-p-off", 765976, 470),
    ("regular/square-letter-q", 766446, 341),
    ("regular/square-letter-r", 766787, 362),
    ("regular/square-letter-s", 767149, 333),
    ("regular/square-letter-t", 767482, 322),
    ("regular/square-letter-u", 767804, 314),
    ("regular/square-letter-v", 768118, 328),
    ("regular/square-letter-w", 768446, 400),
    ("regular/square-letter-x", 768846, 325),
    ("regular/square-letter-y", 769171, 328),
    ("regular/square-letter-z", 769499, 353),
    ("regular/square-library", 769852, 350),
    ("regular/square-list", 770202, 425),
    ("regular/square-menu", 770627, 348),
    ("regular/square-minus", 770975, 298),
    ("regular/square-mouse-pointer", 771273, 440),
    ("regular/square-off", 771713, 372),
    ("regular/square-padding", 772085, 376),
    ("regular/square-padding-bottom", 772461, 298),
    ("regular/square-padding-horizontal", 772759, 323),
    ("regular/square-padding-left", 773082, 298),
    ("regular/square-padding-right", 773380, 299),
    ("regular/square-padding-top", 773679, 297),
    ("regular/square-padding-vertical", 773976, 321),
    ("regular/square-pause", 774297, 360),
    ("regular/square-pen", 774657, 431),
    ("regular/square-percent", 775088, 352),
    ("regular/square-pi", 775440, 362),
    ("regular/square-pilcrow", 775802, 372),
    ("regular/square-play", 776174, 383),
    ("regular/square-plus", 776557, 322),
    ("regular/square-plus-corner", 776879, 352),
    ("regular/square-power", 777231, 344),
    ("regular/square-radical", 777575, 309),
    ("regular/square-round-corner", 777884, 330),
    ("regular/square-scissors", 778214, 454),
    ("regular/square-sigma", 778668, 423),
    ("regular/square-slash", 779091, 316),
    ("regular/square-sparkles", 779407, 611),
    ("regular/square-square", 780018, 326),
    ("regular/square-stack", 780344, 418),
    ("regular/square-star", 780762, 606),
    ("regular/square-stop", 781368, 326),
    ("regular/square-terminal", 781694, 336),
    ("regular/square-text", 782030, 346),
    ("regular/square-text-align-bottom-center", 782376, 323),
    ("regular/square-text-align-bottom-left", 782699, 322),
    ("regular/square-text-align-bottom-right", 783021, 323),
    ("regular/square-text-align-middle-center", 783344, 323),
    ("regular/square-text-align-middle-left", 783667, 322),
    ("regular/square-text-align-middle-right", 783989, 323),
    ("regular/square-text-align-top-center", 784312, 322),
    ("regular/square-text-align-top-left", 784634, 321),
    ("regular/square-text-align-top-right", 784955, 322),
    ("regular/square-user", 785277, 367),
    ("regular/square-user-round", 785644, 348),
    ("regular/square-x", 785992, 332),
    ("regular/squares-exclude", 786324, 429),
    ("regular/squares-intersect", 786753, 620),
    ("regular/squares-subtract", 787373, 500),
    ("regular/squares-unite", 787873, 373),
    ("regular/squircle", 788246, 289),
    ("regular/squircle-dashed", 788535, 664),
    ("regular/squirrel", 789199, 497),
    ("regular/stairs-arrow-down-left", 789696, 392),
    ("regular/stairs-arrow-up-right", 790088, 392),
    ("regular/stamp", 790480, 425),
    ("regular/star", 790905, 591),
    ("regular/star-check", 791496, 544),
    ("regular/star-half", 792040, 443),
    ("regular/star-minus", 792483, 560),
    ("regular/star-off", 793043, 623),
    ("regular/star-plus", 793666, 553),
    ("regular/star-x", 794219, 611),
    ("regular/steering-wheel", 794830, 404),
    ("regular/step-back", 795234, 350),
    ("regular/step-forward", 795584, 347),
    ("regular/stethoscope", 795931, 416),
    ("regular/sticker", 796347, 489),
    ("regular/sticky-note", 796836, 390),
    ("regular/sticky-note-check", 797226, 410),
    ("regular/sticky-note-minus", 797636, 406),
    ("regular/sticky-note-off", 798042, 460),
    ("regular/sticky-note-plus", 798502, 436),
    ("regular/sticky-note-x", 798938, 431),
    ("regular/sticky-notes", 799369, 536),
    ("regular/stone", 799905, 450),
    ("regular/store", 800355, 602),
    ("regular/stretch-horizontal", 800957, 327),
    ("regular/stretch-vertical", 801284, 327),
    ("regular/strikethrough", 801611, 343),
    ("regular/stroke-line-cap-butt", 801954, 375),
    ("regular/stroke-line-cap-round", 802329, 338),
    ("regular/stroke-line-cap-square", 802667, 354),
    ("regular/stroke-line-join-bevel", 803021, 404),
    ("regular/stroke-line-join-miter", 803425, 355),
    ("regular/stroke-line-join-round", 803780, 357),
    ("regular/stroke-width", 804137, 356),
    ("regular/subscript", 804493, 402),
    ("regular/summary", 804895, 364),
    ("regular/sun", 805259, 506),
    ("regular/sun-dim", 805765, 498),
    ("regular/sun-medium", 806263, 508),
    ("regular/sun-moon", 806771, 469),
    ("regular/sun-snow", 807240, 573),
    ("regular/sunrise", 807813, 459),
    ("regular/sunset", 808272, 460),
    ("regular/superscript", 808732, 419),
    ("regular/swatch-book", 809151, 473),
    ("regular/swiss-franc", 809624, 310),
    ("regular/switch-camera", 809934, 431),
    ("regular/sword", 810365, 395),
    ("regular/swords", 810760, 583),
    ("regular/syringe", 811343, 427),
    ("regular/table", 811770, 348),
    ("regular/table-2", 812118, 322),
    ("regular/table-cells-merge", 812440, 373),
    ("regular/table-cells-split", 812813, 348),
    ("regular/table-columns-split", 813161, 554),
    ("regular/table-of-contents", 813715, 374),
    ("regular/table-properties", 814089, 348),
    ("regular/table-rows-split", 814437, 561),
    ("regular/table-tennis", 814998, 489),
    ("regular/tablet", 815487, 328),
    ("regular/tablet-smartphone", 815815, 373),
    ("regular/tablets", 816188, 354),
    ("regular/tag", 816542, 444),
    ("regular/tag-plus", 816986, 476),
    ("regular/tag-x", 817462, 486),
    ("regular/tags", 817948, 521),
    ("regular/tally-1", 818469, 244),
    ("regular/tally-2", 818713, 268),
    ("regular/tally-3", 818981, 293),
    ("regular/tally-4", 819274, 318),
    ("regular/tally-5", 819592, 345),
    ("regular/tangent", 819937, 378),
    ("regular/target", 820315, 329),
    ("regular/telescope", 820644, 669),
    ("regular/tennis-ball", 821313, 337),
    ("regular/tent", 821650, 342),
    ("regular/tent-tree", 821992, 424),
    ("regular/terminal", 822416, 275),
    ("regular/test-tube", 822691, 343),
    ("regular/test-tube-diagonal", 823034, 354),
    ("regular/test-tubes", 823388, 460),
    ("regular/text-align-center", 823848, 294),
    ("regular/text-align-end", 824142, 294),
    ("regular/text-align-justify", 824436, 294),
    ("regular/text-align-justify-center", 824730, 294),
    ("regular/text-align-justify-end", 825024, 295),
    ("regular/text-align-justify-start", 825319, 294),
    ("regular/text-align-start", 825613, 294),
    ("regular/text-cursor", 825907, 353),
    ("regular/text-cursor-input", 826260, 467),
    ("regular/text-initial", 826727, 382),
    ("regular/text-pen", 827109, 437),
    ("regular/text-quote", 827546, 318),
    ("regular/text-search", 827864, 361),
    ("regular/text-wrap", 828225, 343),
    ("regular/theater", 828568, 559),
    ("regular/thermometer", 829127, 278),
    ("regular/thermometer-snowflake", 829405, 502),
    ("regular/thermometer-sun", 829907, 444),
    ("regular/thumbs-down", 830351, 412),
    ("regular/thumbs-up", 830763, 413),
    ("regular/tic-tac-toe", 831176, 456),
    ("regular/ticket", 831632, 412),
    ("regular/ticket-check", 832044, 368),
    ("regular/ticket-minus", 832412, 362),
    ("regular/ticket-percent", 832774, 416),
    ("regular/ticket-plus", 833190, 386),
    ("regular/ticket-slash", 833576, 368),
    ("regular/ticket-x", 833944, 397),
    ("regular/tickets", 834341, 407),
    ("regular/tickets-plane", 834748, 499),
    ("regular/timeline", 835247, 695),
    ("regular/timer", 835942, 342),
    ("regular/timer-off", 836284, 417),
    ("regular/timer-reset", 836701, 356),
    ("regular/toggle-left", 837057, 309),
    ("regular/toggle-right", 837366, 310),
    ("regular/toilet", 837676, 432),
    ("regular/tombstone", 838108, 338),
    ("regular/tool-case", 838446, 634),
    ("regular/toolbox", 839080, 488),
    ("regular/toothbrush", 839568, 390),
    ("regular/toothbrush-sparkles", 839958, 575),
    ("regular/tornado", 840533, 344),
    ("regular/torus", 840877, 315),
    ("regular/touchpad", 841192, 325),
    ("regular/touchpad-off", 841517, 432),
    ("regular/towel-rack", 841949, 386),
    ("regular/tower-control", 842335, 455),
    ("regular/toy-brick", 842790, 387),
    ("regular/tractor", 843177, 570),
    ("regular/traffic-cone", 843747, 523),
    ("regular/trailer", 844270, 455),
    ("regular/train-front", 844725, 445),
    ("regular/train-front-tunnel", 845170, 492),
    ("regular/train-high-speed", 845662, 367),
    ("regular/train-track", 846029, 403),
    ("regular/tram-front", 846432, 429),
    ("regular/transgender", 846861, 454),
    ("regular/trash", 847315, 406),
    ("regular/trash-leaf", 847721, 656),
    ("regular/trash-off", 848377, 497),
    ("regular/tree-deciduous", 848874, 369),
    ("regular/tree-palm", 849243, 551),
    ("regular/tree-pine", 849794, 418),
    ("regular/trees", 850212, 456),
    ("regular/trending-down", 850668, 287),
    ("regular/trending-up", 850955, 285),
    ("regular/trending-up-down", 851240, 346),
    ("regular/triangle", 851586, 304),
    ("regular/triangle-dashed", 851890, 570),
    ("regular/triangle-exclamation-point", 852460, 360),
    ("regular/triangle-right", 852820, 309),
    ("regular/trophy", 853129, 572),
    ("regular/truck", 853701, 486),
    ("regular/truck-electric", 854187, 576),
    ("regular/tube-lotion", 854763, 465),
    ("regular/turkish-lira", 855228, 349),
    ("regular/turntable", 855577, 381),
    ("regular/turtle", 855958, 446),
    ("regular/tv", 856404, 304),
    ("regular/tv-minimal", 856708, 299),
    ("regular/tv-minimal-play", 857007, 418),
    ("regular/type", 857425, 325),
    ("regular/type-outline", 857750, 459),
    ("regular/umbrella", 858209, 375),
    ("regular/umbrella-off", 858584, 471),
    ("regular/underline", 859055, 303),
    ("regular/undo", 859358, 303),
    ("regular/undo-2", 859661, 323),
    ("regular/undo-dot", 859984, 326),
    ("regular/ungroup", 860310, 328),
    ("regular/university", 860638, 573),
    ("regular/unplug", 861211, 507),
    ("regular/upload", 861718, 333),
    ("regular/usb", 862051, 459),
    ("regular/usb-c-port", 862510, 298),
    ("regular/user", 862808, 313),
    ("regular/user-check", 863121, 343),
    ("regular/user-cog", 863464, 651),
    ("regular/user-exclamation-point", 864115, 356),
    ("regular/user-group", 864471, 464),
    ("regular/user-key", 864935, 402),
    ("regular/user-lock", 865337, 396),
    ("regular/user-minus", 865733, 356),
    ("regular/user-pen", 866089, 442),
    ("regular/user-plus", 866531, 399),
    ("regular/user-round", 866930, 293),
    ("regular/user-round-arrow-left", 867223, 355),
    ("regular/user-round-check", 867578, 327),
    ("regular/user-round-clock", 867905, 388),
    ("regular/user-round-cog", 868293, 655),
    ("regular/user-round-exclamation-point", 868948, 356),
    ("regular/user-round-group", 869304, 476),
    ("regular/user-round-key", 869780, 386),
    ("regular/user-round-minus", 870166, 322),
    ("regular/user-round-pen", 870488, 444),
    ("regular/user-round-plus", 870932, 347),
    ("regular/user-round-search", 871279, 366),
    ("regular/user-round-shield", 871645, 487),
    ("regular/user-round-star", 872132, 650),
    ("regular/user-round-stethoscope", 872782, 392),
    ("regular/user-round-x", 873174, 361),
    ("regular/user-search", 873535, 365),
    ("regular/user-shield", 873900, 514),
    ("regular/user-star", 874414, 629),
    ("regular/user-x", 875043, 398),
    ("regular/users", 875441, 399),
    ("regular/users-collaboration", 875840, 496),
    ("regular/users-round", 876336, 351),
    ("regular/users-round-collaboration", 876687, 472),
    ("regular/utensils", 877159, 361),
    ("regular/utensils-crossed", 877520, 437),
    ("regular/utility-pole", 877957, 393),
    ("regular/van", 878350, 512),
    ("regular/variable", 878862, 381),
    ("regular/vault", 879243, 687),
    ("regular/vector-polygon", 879930, 529),
    ("regular/vector-square", 880459, 560),
    ("regular/vegan", 881019, 366),
    ("regular/venetian-mask", 881385, 439),
    ("regular/venus", 881824, 304),
    ("regular/venus-and-mars", 882128, 364),
    ("regular/vibrate", 882492, 348),
    ("regular/vibrate-off", 882840, 429),
    ("regular/video", 883269, 364),
    ("regular/video-off", 883633, 401),
    ("regular/videotape", 884034, 393),
    ("regular/view", 884427, 478),
    ("regular/virus", 884905, 832),
    ("regular/virus-off", 885737, 850),
    ("regular/voicemail", 886587, 334),
    ("regular/volleyball", 886921, 514),
    ("regular/volume", 887435, 405),
    ("regular/volume-1", 887840, 441),
    ("regular/volume-2", 888281, 491),
    ("regular/volume-off", 888772, 551),
    ("regular/volume-x", 889323, 458),
    ("regular/vote", 889781, 333),
    ("regular/wallet", 890114, 401),
    ("regular/wallet-cards", 890515, 390),
    ("regular/wallet-minimal", 890905, 337),
    ("regular/wallpaper", 891242, 411),
    ("regular/wand", 891653, 464),
    ("regular/wand-sparkles", 892117, 549),
    ("regular/warehouse", 892666, 463),
    ("regular/warehouse-waves", 893129, 470),
    ("regular/washing-machine", 893599, 418),
    ("regular/watch", 894017, 456),
    ("regular/waves-arrow-down", 894473, 483),
    ("regular/waves-arrow-up", 894956, 483),
    ("regular/waves-horizontal", 895439, 351),
    ("regular/waves-ladder", 895790, 451),
    ("regular/waves-vertical", 896241, 351),
    ("regular/waypoints", 896592, 472),
    ("regular/webcam", 897064, 343),
    ("regular/webcam-off", 897407, 505),
    ("regular/webhook", 897912, 454),
    ("regular/webhook-off", 898366, 529),
    ("regular/weight", 898895, 375),
    ("regular/weight-tilde", 899270, 437),
    ("regular/wheat", 899707, 917),
    ("regular/wheat-off", 900624, 941),
    ("regular/whistle", 901565, 318),
    ("regular/whole-word", 901883, 398),
    ("regular/wifi", 902281, 373),
    ("regular/wifi-cog", 902654, 715),
    ("regular/wifi-high", 903369, 332),
    ("regular/wifi-lock", 903701, 456),
    ("regular/wifi-low", 904157, 289),
    ("regular/wifi-off", 904446, 513),
    ("regular/wifi-pen", 904959, 500),
    ("regular/wifi-sync", 905459, 525),
    ("regular/wifi-zero", 905984, 247),
    ("regular/wind", 906231, 351),
    ("regular/wind-arrow-down", 906582, 362),
    ("regular/wind-arrow-up", 906944, 362),
    ("regular/wine", 907306, 375),
    ("regular/wine-off", 907681, 483),
    ("regular/workflow", 908164, 366),
    ("regular/worm", 908530, 497),
    ("regular/wrench", 909027, 430),
    ("regular/wrench-off", 909457, 495),
    ("regular/x", 909952, 274),
    ("regular/x-line-top", 910226, 298),
    ("regular/zap", 910524, 413),
    ("regular/zap-off", 910937, 522),
    ("regular/zodiac-aquarius", 911459, 605),
    ("regular/zodiac-aries", 912064, 309),
    ("regular/zodiac-cancer", 912373, 388),
    ("regular/zodiac-capricorn", 912761, 349),
    ("regular/zodiac-gemini", 913110, 362),
    ("regular/zodiac-leo", 913472, 342),
    ("regular/zodiac-libra", 913814, 346),
    ("regular/zodiac-ophiuchus", 914160, 323),
    ("regular/zodiac-pisces", 914483, 323),
    ("regular/zodiac-sagittarius", 914806, 298),
    ("regular/zodiac-scorpio", 915104, 395),
    ("regular/zodiac-taurus", 915499, 292),
    ("regular/zodiac-virgo", 915791, 409),
    ("regular/zoom-in", 916200, 392),
    ("regular/zoom-out", 916592, 349),
];

/// Distinct icon names (sorted; metadata only).
pub const NAMES: &[&str] = &[
    "a-arrow-down",
    "a-arrow-up",
    "a-large-small",
    "activity",
    "ad",
    "air-vent",
    "airplay",
    "alarm-clock",
    "alarm-clock-check",
    "alarm-clock-minus",
    "alarm-clock-off",
    "alarm-clock-plus",
    "alarm-smoke",
    "align-center-horizontal",
    "align-center-vertical",
    "align-end-horizontal",
    "align-end-vertical",
    "align-horizontal-distribute-center",
    "align-horizontal-distribute-end",
    "align-horizontal-distribute-start",
    "align-horizontal-justify-center",
    "align-horizontal-justify-end",
    "align-horizontal-justify-start",
    "align-horizontal-space-around",
    "align-horizontal-space-between",
    "align-start-horizontal",
    "align-start-vertical",
    "align-vertical-distribute-center",
    "align-vertical-distribute-end",
    "align-vertical-distribute-start",
    "align-vertical-justify-center",
    "align-vertical-justify-end",
    "align-vertical-justify-start",
    "align-vertical-space-around",
    "align-vertical-space-between",
    "ambulance",
    "ampersand",
    "ampersands",
    "amphora",
    "anchor",
    "angle",
    "antenna",
    "anvil",
    "aperture",
    "app-window",
    "app-window-mac",
    "app-window-mac-minus",
    "app-window-mac-plus",
    "app-window-mac-x",
    "app-window-minus",
    "app-window-plus",
    "app-window-x",
    "apple",
    "archive",
    "archive-arrow-down",
    "archive-arrow-up",
    "archive-x",
    "armchair",
    "armenian-dram",
    "arrow-big-down",
    "arrow-big-down-dash",
    "arrow-big-left",
    "arrow-big-left-dash",
    "arrow-big-right",
    "arrow-big-right-dash",
    "arrow-big-up",
    "arrow-big-up-dash",
    "arrow-down",
    "arrow-down-0-1",
    "arrow-down-1-0",
    "arrow-down-a-z",
    "arrow-down-from-line",
    "arrow-down-left",
    "arrow-down-narrow-wide",
    "arrow-down-right",
    "arrow-down-to-dot",
    "arrow-down-to-line",
    "arrow-down-up",
    "arrow-down-wide-narrow",
    "arrow-down-z-a",
    "arrow-left",
    "arrow-left-from-line",
    "arrow-left-right",
    "arrow-left-to-line",
    "arrow-right",
    "arrow-right-from-line",
    "arrow-right-left",
    "arrow-right-to-line",
    "arrow-up",
    "arrow-up-0-1",
    "arrow-up-1-0",
    "arrow-up-a-z",
    "arrow-up-down",
    "arrow-up-from-dot",
    "arrow-up-from-line",
    "arrow-up-left",
    "arrow-up-narrow-wide",
    "arrow-up-right",
    "arrow-up-to-line",
    "arrow-up-wide-narrow",
    "arrow-up-z-a",
    "arrows-from-axis-dashed-horizontal",
    "arrows-from-axis-dashed-vertical",
    "arrows-from-axis-horizontal",
    "arrows-from-axis-vertical",
    "arrows-to-axis-dashed-horizontal",
    "arrows-to-axis-dashed-vertical",
    "arrows-to-axis-horizontal",
    "arrows-to-axis-vertical",
    "arrows-up-from-line",
    "asterisk",
    "asterism",
    "astroid",
    "at-sign",
    "atom",
    "audio-lines",
    "audio-lines-off",
    "audio-lines-x",
    "audio-waveform",
    "avocado",
    "award",
    "axe",
    "axis-3d",
    "azerbaijani-manat",
    "baby",
    "backpack",
    "bacon",
    "badge",
    "badge-cent",
    "badge-check",
    "badge-dollar-sign",
    "badge-euro",
    "badge-exclamation-point",
    "badge-indian-rupee",
    "badge-info",
    "badge-japanese-yen",
    "badge-minus",
    "badge-percent",
    "badge-plus",
    "badge-pound-sterling",
    "badge-question-mark",
    "badge-russian-ruble",
    "badge-swiss-franc",
    "badge-turkish-lira",
    "badge-x",
    "baggage-claim",
    "balcony",
    "ball-wave",
    "balloon",
    "ban",
    "banana",
    "bandage",
    "bangladeshi-taka",
    "banknote",
    "banknote-arrow-down",
    "banknote-arrow-up",
    "banknote-check",
    "banknote-x",
    "barcode",
    "barrel",
    "baseball",
    "baseline",
    "basketball",
    "bath",
    "battery",
    "battery-charging",
    "battery-exclamation-point",
    "battery-full",
    "battery-low",
    "battery-medium",
    "battery-plus",
    "beach-ball",
    "beaker",
    "bean",
    "bean-off",
    "bed",
    "bed-double",
    "bed-single",
    "beef",
    "beef-off",
    "beer",
    "beer-off",
    "belarusian-ruble",
    "bell",
    "bell-check",
    "bell-dot",
    "bell-electric",
    "bell-minus",
    "bell-off",
    "bell-plus",
    "bell-ring",
    "between-horizontal-end",
    "between-horizontal-start",
    "between-vertical-end",
    "between-vertical-start",
    "biceps-flexed",
    "binary",
    "binoculars",
    "biohazard",
    "bird",
    "birdhouse",
    "bitcoin",
    "blend",
    "blender",
    "blinds",
    "blocks",
    "bluetooth",
    "bluetooth-connected",
    "bluetooth-off",
    "bluetooth-searching",
    "bolt",
    "bomb",
    "bone",
    "bone-fracture",
    "book",
    "book-a",
    "book-audio",
    "book-bookmark",
    "book-check",
    "book-copy",
    "book-dashed",
    "book-down",
    "book-exclamation-point",
    "book-headphones",
    "book-heart",
    "book-image",
    "book-key",
    "book-lock",
    "book-minus",
    "book-open",
    "book-open-check",
    "book-open-text",
    "book-plus",
    "book-search",
    "book-text",
    "book-type",
    "book-up",
    "book-up-2",
    "book-user",
    "book-x",
    "bookmark",
    "bookmark-check",
    "bookmark-minus",
    "bookmark-off",
    "bookmark-plus",
    "bookmark-x",
    "boom-box",
    "bot",
    "bot-check",
    "bot-message-square",
    "bot-minus",
    "bot-off",
    "bot-plus",
    "bot-x",
    "bottle-wine",
    "bow-arrow",
    "bowl-chopsticks",
    "bowling",
    "box",
    "box-dashed",
    "boxes",
    "boxes-linked",
    "boxing-glove",
    "braces",
    "braces-sigma",
    "brackets",
    "brain",
    "brain-circuit",
    "brain-cog",
    "brain-off",
    "brick-wall",
    "brick-wall-fire",
    "brick-wall-shield",
    "bridge",
    "briefcase",
    "briefcase-business",
    "briefcase-conveyor-belt",
    "briefcase-medical",
    "briefcase-plus",
    "bring-to-front",
    "broccoli",
    "broom",
    "broom-sparkles",
    "brush",
    "brush-cleaning",
    "bubbles",
    "bug",
    "bug-off",
    "bug-play",
    "bug-stop",
    "bug-x",
    "building",
    "building-complex",
    "building-complex-plus",
    "bus",
    "bus-front",
    "cable",
    "cable-car",
    "cake",
    "cake-slice",
    "calculator",
    "calendar",
    "calendar-1",
    "calendar-arrow-down",
    "calendar-arrow-left",
    "calendar-arrow-right",
    "calendar-arrow-up",
    "calendar-check",
    "calendar-check-2",
    "calendar-chevrons-left",
    "calendar-chevrons-right",
    "calendar-clock",
    "calendar-cog",
    "calendar-days",
    "calendar-fold",
    "calendar-heart",
    "calendar-minus",
    "calendar-minus-2",
    "calendar-off",
    "calendar-plus",
    "calendar-plus-2",
    "calendar-range",
    "calendar-rss",
    "calendar-search",
    "calendar-sync",
    "calendar-x",
    "calendar-x-2",
    "calendars",
    "camcorder",
    "camcorder-off",
    "camera",
    "camera-off",
    "can",
    "can-soda",
    "candy",
    "candy-cane",
    "candy-off",
    "cannabis",
    "cannabis-off",
    "cap",
    "captions",
    "captions-off",
    "car",
    "car-battery",
    "car-front",
    "car-taxi-front",
    "caravan",
    "card-sim",
    "carets-from-axis-dashed-horizontal",
    "carets-from-axis-dashed-vertical",
    "carets-from-axis-horizontal",
    "carets-from-axis-vertical",
    "carets-to-axis-dashed-horizontal",
    "carets-to-axis-dashed-vertical",
    "carets-to-axis-horizontal",
    "carets-to-axis-vertical",
    "carrot",
    "carton",
    "carton-off",
    "case-lower",
    "case-sensitive",
    "case-upper",
    "cassette-tape",
    "cast",
    "castle",
    "cat",
    "cctv",
    "cctv-off",
    "certificate",
    "chart-area",
    "chart-bar",
    "chart-bar-big",
    "chart-bar-decreasing",
    "chart-bar-increasing",
    "chart-bar-stacked",
    "chart-bell-curve",
    "chart-candlestick",
    "chart-column",
    "chart-column-big",
    "chart-column-decreasing",
    "chart-column-increasing",
    "chart-column-stacked",
    "chart-gantt",
    "chart-line",
    "chart-network",
    "chart-no-axes-column",
    "chart-no-axes-column-decreasing",
    "chart-no-axes-column-increasing",
    "chart-no-axes-combined",
    "chart-no-axes-gantt",
    "chart-pie",
    "chart-quadrant",
    "chart-radar",
    "chart-scatter",
    "chart-spline",
    "check",
    "check-check",
    "check-line",
    "cheese",
    "chef-hat",
    "cherry",
    "chess-bishop",
    "chess-king",
    "chess-knight",
    "chess-pawn",
    "chess-queen",
    "chess-rook",
    "chevron-down",
    "chevron-first",
    "chevron-last",
    "chevron-left",
    "chevron-right",
    "chevron-up",
    "chevrons-down",
    "chevrons-down-up",
    "chevrons-down-up-offset",
    "chevrons-from-axis-dashed-horizontal",
    "chevrons-from-axis-dashed-vertical",
    "chevrons-from-axis-horizontal",
    "chevrons-from-axis-vertical",
    "chevrons-left",
    "chevrons-left-right",
    "chevrons-left-right-ellipsis",
    "chevrons-right",
    "chevrons-right-left",
    "chevrons-right-left-offset",
    "chevrons-to-axis-dashed-horizontal",
    "chevrons-to-axis-dashed-vertical",
    "chevrons-to-axis-horizontal",
    "chevrons-to-axis-vertical",
    "chevrons-up",
    "chevrons-up-down",
    "chocolate-bar",
    "church",
    "cigarette",
    "cigarette-off",
    "cinema",
    "circle",
    "circle-arrow-down",
    "circle-arrow-down-left-exit",
    "circle-arrow-down-right-exit",
    "circle-arrow-left",
    "circle-arrow-right",
    "circle-arrow-up",
    "circle-arrow-up-left-exit",
    "circle-arrow-up-right-exit",
    "circle-bounce",
    "circle-check",
    "circle-check-big",
    "circle-chevron-down",
    "circle-chevron-left",
    "circle-chevron-right",
    "circle-chevron-up",
    "circle-chevrons-down",
    "circle-chevrons-left",
    "circle-chevrons-right",
    "circle-chevrons-up",
    "circle-dashed",
    "circle-dashed-check",
    "circle-divide",
    "circle-dollar-sign",
    "circle-dot",
    "circle-dot-dashed",
    "circle-ellipsis",
    "circle-equal",
    "circle-euro",
    "circle-exclamation-point",
    "circle-fading-arrow-up",
    "circle-fading-check",
    "circle-fading-play",
    "circle-fading-plus",
    "circle-gauge",
    "circle-letter-a",
    "circle-letter-b",
    "circle-letter-c",
    "circle-letter-d",
    "circle-letter-e",
    "circle-letter-f",
    "circle-letter-g",
    "circle-letter-h",
    "circle-letter-i",
    "circle-letter-j",
    "circle-letter-k",
    "circle-letter-l",
    "circle-letter-m",
    "circle-letter-n",
    "circle-letter-o",
    "circle-letter-p",
    "circle-letter-p-off",
    "circle-letter-q",
    "circle-letter-r",
    "circle-letter-s",
    "circle-letter-t",
    "circle-letter-u",
    "circle-letter-v",
    "circle-letter-w",
    "circle-letter-x",
    "circle-letter-y",
    "circle-letter-z",
    "circle-list",
    "circle-minus",
    "circle-off",
    "circle-pause",
    "circle-percent",
    "circle-person-arms-spread",
    "circle-pile",
    "circle-play",
    "circle-plus",
    "circle-pound-sterling",
    "circle-power",
    "circle-question-mark",
    "circle-slash",
    "circle-slash-2",
    "circle-small",
    "circle-speed-lines",
    "circle-star",
    "circle-stop",
    "circle-user",
    "circle-user-round",
    "circle-x",
    "circuit-board",
    "citrus",
    "clapperboard",
    "clef-alto",
    "clef-bass",
    "clef-treble",
    "clipboard",
    "clipboard-check",
    "clipboard-clock",
    "clipboard-copy",
    "clipboard-list",
    "clipboard-minus",
    "clipboard-paste",
    "clipboard-pen",
    "clipboard-pen-line",
    "clipboard-plus",
    "clipboard-type",
    "clipboard-x",
    "clock",
    "clock-1",
    "clock-10",
    "clock-11",
    "clock-12",
    "clock-2",
    "clock-3",
    "clock-4",
    "clock-5",
    "clock-6",
    "clock-7",
    "clock-8",
    "clock-9",
    "clock-arrow-down",
    "clock-arrow-left",
    "clock-arrow-right",
    "clock-arrow-up",
    "clock-check",
    "clock-exclamation-point",
    "clock-fading",
    "clock-plus",
    "closed-caption",
    "cloud",
    "cloud-backup",
    "cloud-check",
    "cloud-cog",
    "cloud-download",
    "cloud-drizzle",
    "cloud-exclamation-point",
    "cloud-fog",
    "cloud-hail",
    "cloud-lightning",
    "cloud-moon",
    "cloud-moon-rain",
    "cloud-off",
    "cloud-rain",
    "cloud-rain-wind",
    "cloud-snow",
    "cloud-sun",
    "cloud-sun-rain",
    "cloud-sync",
    "cloud-upload",
    "cloudy",
    "clover",
    "club",
    "code",
    "code-xml",
    "coffee",
    "cog",
    "coins",
    "columns-2",
    "columns-2-plus-left",
    "columns-2-plus-right",
    "columns-3",
    "columns-3-cog",
    "columns-4",
    "combine",
    "command",
    "compass",
    "component",
    "computer",
    "concierge-bell",
    "cone",
    "construction",
    "contact",
    "contact-round",
    "container",
    "contrast",
    "cookie",
    "cooking-pot",
    "copy",
    "copy-check",
    "copy-minus",
    "copy-plus",
    "copy-slash",
    "copy-x",
    "copyleft",
    "corner-down-left",
    "corner-down-right",
    "corner-left-down",
    "corner-left-up",
    "corner-right-down",
    "corner-right-up",
    "corner-up-left",
    "corner-up-right",
    "cpu",
    "cpu-ai",
    "creative-commons",
    "credit-card",
    "credit-card-check",
    "credit-card-minus",
    "credit-card-plus",
    "credit-card-reader",
    "credit-card-x",
    "croissant",
    "crop",
    "cross",
    "crosshair",
    "crown",
    "cuboid",
    "cup-soda",
    "cupcake",
    "currency",
    "cylinder",
    "dam",
    "database",
    "database-arrow-down",
    "database-arrow-up",
    "database-backup",
    "database-check",
    "database-cog",
    "database-minus",
    "database-plus",
    "database-search",
    "database-x",
    "database-zap",
    "decimals-arrow-left",
    "decimals-arrow-right",
    "delete",
    "dessert",
    "diagram-flow-horizontal",
    "diagram-flow-vertical",
    "diagram-sankey",
    "diameter",
    "diamond",
    "diamond-minus",
    "diamond-percent",
    "diamond-plus",
    "dice-1",
    "dice-2",
    "dice-3",
    "dice-4",
    "dice-5",
    "dice-6",
    "dices",
    "diff",
    "disc",
    "disc-2",
    "disc-3",
    "disc-album",
    "display-port",
    "divide",
    "dna",
    "dna-off",
    "dock",
    "dog",
    "doghouse",
    "dollar-sign",
    "dome",
    "donut",
    "door-closed",
    "door-closed-cog",
    "door-closed-locked",
    "door-closed-package",
    "door-open",
    "door-stairwell",
    "dot",
    "download",
    "drafting-compass",
    "drama",
    "drill",
    "drone",
    "droplet",
    "droplet-off",
    "droplets",
    "drum",
    "drumstick",
    "dumbbell",
    "ear",
    "ear-off",
    "earbuds",
    "earbuds-off",
    "earth",
    "earth-lock",
    "eclipse",
    "egg",
    "egg-fried",
    "egg-off",
    "eighth-note",
    "eighth-notes",
    "eject",
    "elevator",
    "ellipse",
    "ellipsis",
    "ellipsis-vertical",
    "emirati-dirham",
    "engine",
    "equal",
    "equal-approximately",
    "equal-approximately-not",
    "equal-not",
    "eraser",
    "ethernet-port",
    "euro",
    "ev-charger",
    "exclamation-mark",
    "expand",
    "external-link",
    "eye",
    "eye-closed",
    "eye-dashed",
    "eye-off",
    "face-angry",
    "face-expressionless",
    "face-grinning",
    "face-neutral",
    "face-slightly-frowning",
    "face-slightly-smiling",
    "face-slightly-smiling-plus",
    "factory",
    "fan",
    "fast-forward",
    "faucet",
    "feather",
    "fence",
    "ferris-wheel",
    "file",
    "file-archive",
    "file-axis-3d",
    "file-badge",
    "file-box",
    "file-braces",
    "file-braces-corner",
    "file-chart-column",
    "file-chart-column-increasing",
    "file-chart-line",
    "file-chart-pie",
    "file-check",
    "file-check-corner",
    "file-clock",
    "file-code",
    "file-code-corner",
    "file-cog",
    "file-database",
    "file-diff",
    "file-digit",
    "file-down",
    "file-exclamation-point",
    "file-headphone",
    "file-heart",
    "file-image",
    "file-input",
    "file-key",
    "file-lock",
    "file-minus",
    "file-minus-corner",
    "file-music",
    "file-output",
    "file-pen",
    "file-pen-line",
    "file-play",
    "file-plus",
    "file-plus-corner",
    "file-question-mark",
    "file-scan",
    "file-search",
    "file-search-corner",
    "file-signal",
    "file-sliders",
    "file-spreadsheet",
    "file-stack",
    "file-symlink",
    "file-terminal",
    "file-text",
    "file-text-sparkles",
    "file-type",
    "file-type-corner",
    "file-up",
    "file-user",
    "file-video-camera",
    "file-volume",
    "file-x",
    "file-x-corner",
    "files",
    "film",
    "fingerprint-pattern",
    "fire-extinguisher",
    "fish",
    "fish-off",
    "fish-symbol",
    "fishing-hook",
    "fishing-rod",
    "flag",
    "flag-off",
    "flag-triangle-left",
    "flag-triangle-right",
    "flame",
    "flame-kindling",
    "flashlight",
    "flashlight-off",
    "flask-conical",
    "flask-conical-off",
    "flask-round",
    "flower",
    "flower-2",
    "focus",
    "folder",
    "folder-archive",
    "folder-bookmark",
    "folder-check",
    "folder-clock",
    "folder-closed",
    "folder-code",
    "folder-cog",
    "folder-dot",
    "folder-down",
    "folder-git",
    "folder-git-2",
    "folder-heart",
    "folder-input",
    "folder-kanban",
    "folder-key",
    "folder-lock",
    "folder-minus",
    "folder-network",
    "folder-open",
    "folder-open-dot",
    "folder-output",
    "folder-pen",
    "folder-plus",
    "folder-plus-corner",
    "folder-root",
    "folder-search",
    "folder-search-2",
    "folder-symlink",
    "folder-sync",
    "folder-tree",
    "folder-up",
    "folder-user",
    "folder-users",
    "folder-x",
    "folders",
    "football",
    "football-helmet",
    "footprints",
    "forklift",
    "form",
    "forward",
    "frame",
    "fuel",
    "fullscreen",
    "funnel",
    "funnel-plus",
    "funnel-x",
    "galaxy",
    "gallery-horizontal",
    "gallery-horizontal-end",
    "gallery-thumbnails",
    "gallery-vertical",
    "gallery-vertical-end",
    "gamepad",
    "gamepad-2",
    "gamepad-directional",
    "gap-horizontal",
    "gap-vertical",
    "gauge",
    "gavel",
    "gem",
    "georgian-lari",
    "germ",
    "germ-off",
    "ghost",
    "gift",
    "git-branch",
    "git-branch-minus",
    "git-branch-plus",
    "git-commit-horizontal",
    "git-commit-vertical",
    "git-compare",
    "git-compare-arrows",
    "git-fork",
    "git-graph",
    "git-merge",
    "git-merge-conflict",
    "git-pull-request",
    "git-pull-request-arrow",
    "git-pull-request-closed",
    "git-pull-request-create",
    "git-pull-request-create-arrow",
    "git-pull-request-draft",
    "glass-water",
    "glasses",
    "globe",
    "globe-ban",
    "globe-check",
    "globe-clock",
    "globe-code",
    "globe-lock",
    "globe-off",
    "globe-plus",
    "globe-x",
    "goal",
    "golf-ball",
    "gpu",
    "graduation-cap",
    "grape",
    "graph-hub",
    "graph-path",
    "graph-ring",
    "graph-star",
    "grid-2x2",
    "grid-2x2-check",
    "grid-2x2-plus",
    "grid-2x2-x",
    "grid-3x2",
    "grid-3x3",
    "grid-3x3-off",
    "grid-lines",
    "grid-lines-horizontal",
    "grid-lines-vertical",
    "grip",
    "grip-horizontal",
    "grip-vertical",
    "groceries",
    "group",
    "guitar",
    "guitar-electric",
    "half-note",
    "ham",
    "hamburger",
    "hammer",
    "hand",
    "hand-coins",
    "hand-fist",
    "hand-grab",
    "hand-heart",
    "hand-helping",
    "hand-metal",
    "hand-platter",
    "hand-truck",
    "handbag",
    "handle-bottom-right",
    "hands-folded",
    "handshake",
    "hard-drive",
    "hard-drive-download",
    "hard-drive-upload",
    "hard-hat",
    "hash",
    "hat-glasses",
    "haze",
    "hd",
    "hdmi-port",
    "heading-1",
    "heading-2",
    "heading-3",
    "heading-4",
    "heading-5",
    "heading-6",
    "headphone-off",
    "headphones",
    "headset",
    "heart",
    "heart-crack",
    "heart-handshake",
    "heart-minus",
    "heart-off",
    "heart-plus",
    "heart-pulse",
    "heart-x",
    "heater",
    "helicopter",
    "hexagon",
    "highlighter",
    "hiking-stick",
    "hockey-stick",
    "hole",
    "hop",
    "hop-off",
    "hospital",
    "hot-air-balloon",
    "hotel",
    "hourglass",
    "hourglass-cog",
    "house",
    "house-arrow-left",
    "house-arrow-right",
    "house-cog",
    "house-heart",
    "house-plug",
    "house-plus",
    "house-plus-center",
    "house-wifi",
    "houses",
    "ice-cream-bowl",
    "ice-cream-cone",
    "ice-skate",
    "id-card",
    "id-card-lanyard",
    "image",
    "image-down",
    "image-exclamation-point",
    "image-minus",
    "image-off",
    "image-play",
    "image-plus",
    "image-sparkles",
    "image-up",
    "image-upscale",
    "images",
    "import",
    "inbox",
    "indian-rupee",
    "infinity",
    "info",
    "inspection-panel",
    "italic",
    "iteration-ccw",
    "iteration-cw",
    "iv-bag",
    "jacket",
    "japanese-yen",
    "joystick",
    "kanban",
    "kayak",
    "kazakh-tenge",
    "key",
    "key-round",
    "key-square",
    "keyboard",
    "keyboard-music",
    "keyboard-off",
    "lambda",
    "lamp",
    "lamp-ceiling",
    "lamp-desk",
    "lamp-floor",
    "lamp-wall-down",
    "lamp-wall-up",
    "land-plot",
    "landmark",
    "languages",
    "laptop",
    "laptop-minimal",
    "laptop-minimal-check",
    "laser",
    "lasso",
    "lasso-select",
    "layer-arrow-down",
    "layer-arrow-up",
    "layers",
    "layers-2",
    "layers-arrow-down",
    "layers-arrow-up",
    "layers-minus",
    "layers-plus",
    "layout-arrow-down",
    "layout-arrow-right",
    "layout-dashboard",
    "layout-freeform",
    "layout-grid",
    "layout-grid-circles",
    "layout-grid-plus",
    "layout-list",
    "layout-panel-left",
    "layout-panel-top",
    "layout-template",
    "leaf",
    "leafy-green",
    "lectern",
    "lens",
    "lens-concave",
    "lens-convex",
    "letter-a",
    "letter-b",
    "letter-c",
    "letter-d",
    "letter-e",
    "letter-f",
    "letter-g",
    "letter-h",
    "letter-i",
    "letter-j",
    "letter-k",
    "letter-l",
    "letter-m",
    "letter-n",
    "letter-o",
    "letter-p",
    "letter-q",
    "letter-r",
    "letter-s",
    "letter-spacing",
    "letter-t",
    "letter-u",
    "letter-v",
    "letter-w",
    "letter-x",
    "letter-y",
    "letter-z",
    "letters",
    "library",
    "library-big",
    "life-buoy",
    "ligature",
    "lightbulb",
    "lightbulb-off",
    "lighthouse",
    "line-dot-bottom-vertical",
    "line-dot-left-horizontal",
    "line-dot-right-horizontal",
    "line-dot-top-vertical",
    "line-height",
    "line-squiggle",
    "line-style",
    "link",
    "link-broken",
    "link-horizontal",
    "link-horizontal-broken",
    "link-horizontal-off",
    "link-interlocked",
    "link-off",
    "list",
    "list-check",
    "list-checks",
    "list-chevrons-down-up",
    "list-chevrons-up-down",
    "list-clock",
    "list-collapse",
    "list-end",
    "list-filter",
    "list-filter-plus",
    "list-indent-decrease",
    "list-indent-increase",
    "list-minus",
    "list-music",
    "list-ordered",
    "list-plus",
    "list-restart",
    "list-sort-ascending",
    "list-sort-descending",
    "list-start",
    "list-todo",
    "list-tree",
    "list-video",
    "list-x",
    "list-x-corner",
    "loader",
    "loader-circle",
    "loader-pinwheel",
    "locate",
    "locate-fixed",
    "locate-off",
    "lock",
    "lock-keyhole",
    "lock-keyhole-open",
    "lock-open",
    "log-in",
    "log-out",
    "logs",
    "lollipop",
    "luggage",
    "magnet",
    "mail",
    "mail-badge",
    "mail-check",
    "mail-clock",
    "mail-dot",
    "mail-exclamation-point",
    "mail-minus",
    "mail-open",
    "mail-pen",
    "mail-plus",
    "mail-question-mark",
    "mail-search",
    "mail-send",
    "mail-x",
    "mailbox",
    "mails",
    "mango",
    "map",
    "map-minus",
    "map-pin",
    "map-pin-check",
    "map-pin-check-inside",
    "map-pin-house",
    "map-pin-minus",
    "map-pin-minus-inside",
    "map-pin-off",
    "map-pin-pen",
    "map-pin-plus",
    "map-pin-plus-inside",
    "map-pin-search",
    "map-pin-x",
    "map-pin-x-inside",
    "map-pinned",
    "map-plus",
    "margin",
    "margin-bottom",
    "margin-horizontal",
    "margin-left",
    "margin-right",
    "margin-top",
    "margin-vertical",
    "mars",
    "mars-stroke",
    "martini",
    "maximize",
    "maximize-2",
    "medal",
    "megaphone",
    "megaphone-off",
    "memory-stick",
    "menu",
    "merge",
    "message-circle",
    "message-circle-check",
    "message-circle-code",
    "message-circle-dashed",
    "message-circle-dashed-check",
    "message-circle-exclamation-point",
    "message-circle-heart",
    "message-circle-more",
    "message-circle-off",
    "message-circle-plus",
    "message-circle-question-mark",
    "message-circle-reply",
    "message-circle-text",
    "message-circle-x",
    "message-square",
    "message-square-check",
    "message-square-code",
    "message-square-dashed",
    "message-square-diff",
    "message-square-dot",
    "message-square-exclamation-point",
    "message-square-heart",
    "message-square-lock",
    "message-square-more",
    "message-square-off",
    "message-square-plus",
    "message-square-quote",
    "message-square-reply",
    "message-square-share",
    "message-square-text",
    "message-square-x",
    "messages-circle",
    "messages-square",
    "metronome",
    "mic",
    "mic-audio-lines",
    "mic-off",
    "mic-signal",
    "mic-vocal",
    "microchip",
    "microscope",
    "microwave",
    "midi-port",
    "milestone",
    "milk",
    "milk-off",
    "minimize",
    "minimize-2",
    "minus",
    "mirror-rectangular",
    "mirror-round",
    "monitor",
    "monitor-activity",
    "monitor-check",
    "monitor-cloud",
    "monitor-cog",
    "monitor-dot",
    "monitor-down",
    "monitor-off",
    "monitor-pause",
    "monitor-pc",
    "monitor-play",
    "monitor-smartphone",
    "monitor-speaker",
    "monitor-stop",
    "monitor-up",
    "monitor-x",
    "moon",
    "moon-star",
    "mop",
    "mop-sparkles",
    "moped",
    "mosque",
    "motorbike",
    "mound-shovel",
    "mountain",
    "mountain-snow",
    "mouse",
    "mouse-left",
    "mouse-off",
    "mouse-pointer",
    "mouse-pointer-2",
    "mouse-pointer-2-off",
    "mouse-pointer-ban",
    "mouse-pointer-click",
    "mouse-right",
    "mouth",
    "mouth-off",
    "move",
    "move-3d",
    "move-diagonal",
    "move-diagonal-2",
    "move-down",
    "move-down-left",
    "move-down-right",
    "move-horizontal",
    "move-left",
    "move-right",
    "move-up",
    "move-up-left",
    "move-up-right",
    "move-vertical",
    "navigation",
    "navigation-off",
    "navigation-vertical",
    "navigation-vertical-off",
    "nepali-rupee",
    "network",
    "newspaper",
    "nfc",
    "nigerian-naira",
    "non-binary",
    "notebook",
    "notebook-dot",
    "notebook-pen",
    "notebook-tabs",
    "notebook-text",
    "notepad-text",
    "notepad-text-dashed",
    "numbers",
    "nut",
    "nut-off",
    "octagon",
    "octagon-exclamation-point",
    "octagon-minus",
    "octagon-pause",
    "octagon-x",
    "omega",
    "opacity",
    "option",
    "orbit",
    "origami",
    "package",
    "package-2",
    "package-arrow-bend-up-left",
    "package-check",
    "package-minus",
    "package-open",
    "package-pen",
    "package-plus",
    "package-question-mark",
    "package-search",
    "package-x",
    "paint-bucket",
    "paint-gun",
    "paint-roller",
    "paintbrush",
    "paintbrush-vertical",
    "palette",
    "panda",
    "panel-bottom",
    "panel-bottom-close",
    "panel-bottom-dashed",
    "panel-bottom-open",
    "panel-left",
    "panel-left-close",
    "panel-left-dashed",
    "panel-left-open",
    "panel-left-right-dashed",
    "panel-right",
    "panel-right-close",
    "panel-right-dashed",
    "panel-right-open",
    "panel-top",
    "panel-top-bottom-dashed",
    "panel-top-close",
    "panel-top-dashed",
    "panel-top-open",
    "panels-left-bottom",
    "panels-right-bottom",
    "panels-top-left",
    "paper-bag",
    "paperclip",
    "parasol",
    "parentheses",
    "park",
    "parking-meter",
    "party-popper",
    "pause",
    "paw-print",
    "pc-case",
    "pen",
    "pen-line",
    "pen-off",
    "pen-tool",
    "pencil",
    "pencil-line",
    "pencil-off",
    "pencil-ruler",
    "pencil-sparkles",
    "pentagon",
    "percent",
    "perfume-bottle",
    "person",
    "person-arms-spread",
    "person-cycling",
    "person-ellipse",
    "person-height",
    "person-running",
    "person-sitting",
    "person-swimming",
    "person-walking",
    "person-walking-cane",
    "person-walking-stick",
    "person-wheelchair",
    "person-wheelchair-mobility",
    "persons-holding-hands",
    "phi",
    "philippine-peso",
    "phone",
    "phone-call",
    "phone-forwarded",
    "phone-incoming",
    "phone-log",
    "phone-missed",
    "phone-off",
    "phone-outgoing",
    "pi",
    "piano",
    "pickaxe",
    "picture-in-picture",
    "picture-in-picture-2",
    "piggy-bank",
    "pilcrow",
    "pilcrow-left",
    "pilcrow-right",
    "pill",
    "pill-bottle",
    "pin",
    "pin-off",
    "pipette",
    "pizza",
    "plane",
    "plane-landing",
    "plane-off",
    "plane-takeoff",
    "plant-pot",
    "play",
    "play-off",
    "playing-card",
    "playing-cards",
    "playing-cards-fan",
    "plug",
    "plug-2",
    "plug-zap",
    "plus",
    "pocket-knife",
    "podium",
    "pointer",
    "pointer-off",
    "popcorn",
    "popsicle",
    "pound-sterling",
    "power",
    "power-off",
    "presentation",
    "printer",
    "printer-3d",
    "printer-check",
    "printer-x",
    "projector",
    "proportions",
    "puzzle",
    "pyramid",
    "qr-code",
    "question-mark",
    "quote",
    "rabbit",
    "radar",
    "radiation",
    "radical",
    "radio",
    "radio-off",
    "radio-receiver",
    "radio-tower",
    "radius",
    "rainbow",
    "rat",
    "ratio",
    "receipt",
    "receipt-cent",
    "receipt-euro",
    "receipt-indian-rupee",
    "receipt-japanese-yen",
    "receipt-pound-sterling",
    "receipt-russian-ruble",
    "receipt-swiss-franc",
    "receipt-text",
    "receipt-turkish-lira",
    "rectangle-circle",
    "rectangle-ellipsis",
    "rectangle-goggles",
    "rectangle-horizontal",
    "rectangle-horizontal-play",
    "rectangle-horizontal-plus",
    "rectangle-vertical",
    "rectangle-vertical-arrow-down",
    "recycle",
    "redo",
    "redo-2",
    "redo-dot",
    "refresh-ccw",
    "refresh-ccw-dot",
    "refresh-cw",
    "refresh-cw-off",
    "refrigerator",
    "regex",
    "remove-formatting",
    "repeat",
    "repeat-1",
    "repeat-2",
    "repeat-off",
    "replace",
    "replace-all",
    "reply",
    "reply-all",
    "rewind",
    "ribbon",
    "road",
    "robot-arm",
    "robot-vacuum",
    "rocket",
    "rocking-chair",
    "roller-coaster",
    "rose",
    "rotate-3d",
    "rotate-ccw",
    "rotate-ccw-clock",
    "rotate-ccw-key",
    "rotate-ccw-square",
    "rotate-cw",
    "rotate-cw-clock",
    "rotate-cw-fading-clock",
    "rotate-cw-square",
    "route",
    "route-arrow-right",
    "route-off",
    "router",
    "rows-2",
    "rows-2-plus-bottom",
    "rows-2-plus-top",
    "rows-3",
    "rows-4",
    "rss",
    "rugby-ball",
    "ruler",
    "ruler-dimension-line",
    "russian-ruble",
    "sailboat",
    "salad",
    "sandwich",
    "satellite",
    "satellite-dish",
    "saudi-riyal",
    "save",
    "save-all",
    "save-check",
    "save-off",
    "save-pen",
    "save-plus",
    "scale",
    "scale-3d",
    "scaling",
    "scan",
    "scan-barcode",
    "scan-box",
    "scan-eye",
    "scan-face",
    "scan-heart",
    "scan-line",
    "scan-qr-code",
    "scan-search",
    "scan-square",
    "scan-text",
    "school",
    "scissors",
    "scissors-line-dashed",
    "scooter",
    "scratch-blocks",
    "screen-share",
    "screen-share-off",
    "screw",
    "screwdriver",
    "scroll",
    "scroll-text",
    "search",
    "search-check",
    "search-code",
    "search-exclamation-point",
    "search-slash",
    "search-sparkles",
    "search-x",
    "section",
    "send",
    "send-horizontal",
    "send-to-back",
    "separator-horizontal",
    "separator-vertical",
    "server",
    "server-cog",
    "server-crash",
    "server-nas",
    "server-off",
    "server-plus",
    "settings",
    "settings-2",
    "shapes",
    "share",
    "share-2",
    "sheet",
    "shell",
    "shelving-unit",
    "shield",
    "shield-ban",
    "shield-check",
    "shield-cog",
    "shield-cog-corner",
    "shield-ellipsis",
    "shield-exclamation-point",
    "shield-half",
    "shield-house",
    "shield-keyhole",
    "shield-lock",
    "shield-minus",
    "shield-off",
    "shield-plus",
    "shield-question-mark",
    "shield-user",
    "shield-x",
    "ship",
    "ship-cargo",
    "ship-wheel",
    "shirt",
    "shopping-bag",
    "shopping-basket",
    "shopping-cart",
    "shopping-cart-minus",
    "shopping-cart-plus",
    "shovel",
    "shower-head",
    "shredder",
    "shrimp",
    "shrimp-off",
    "shrink",
    "shrub",
    "shuffle",
    "shuttlecock",
    "sigma",
    "signal",
    "signal-high",
    "signal-low",
    "signal-medium",
    "signal-zero",
    "signature",
    "signpost",
    "signpost-big",
    "siren",
    "siren-off",
    "sixteenth-notes",
    "skip-back",
    "skip-forward",
    "skull",
    "slash",
    "slice",
    "sliders-horizontal",
    "sliders-vertical",
    "smartphone",
    "smartphone-charging",
    "smartphone-nfc",
    "smartphone-user-round",
    "snail",
    "snowflake",
    "soap-dispenser-droplet",
    "sofa",
    "solar-panel",
    "soup",
    "space",
    "spade",
    "sparkle",
    "sparkles",
    "speaker",
    "speech",
    "spell-check",
    "spell-check-2",
    "spline",
    "spline-pointer",
    "split",
    "spool",
    "sport-shoe",
    "spotlight",
    "spray-can",
    "sprout",
    "square",
    "square-activity",
    "square-arrow-down",
    "square-arrow-down-enter",
    "square-arrow-down-exit",
    "square-arrow-down-left",
    "square-arrow-down-left-enter",
    "square-arrow-down-left-exit",
    "square-arrow-down-right",
    "square-arrow-down-right-enter",
    "square-arrow-down-right-exit",
    "square-arrow-left",
    "square-arrow-left-enter",
    "square-arrow-left-exit",
    "square-arrow-right",
    "square-arrow-right-enter",
    "square-arrow-right-exit",
    "square-arrow-up",
    "square-arrow-up-enter",
    "square-arrow-up-exit",
    "square-arrow-up-left",
    "square-arrow-up-left-enter",
    "square-arrow-up-left-exit",
    "square-arrow-up-right",
    "square-arrow-up-right-enter",
    "square-arrow-up-right-exit",
    "square-asterisk",
    "square-axis-dashed-horizontal",
    "square-axis-dashed-vertical",
    "square-axis-horizontal",
    "square-axis-vertical",
    "square-bookmark",
    "square-bottom-dashed-scissors",
    "square-chart-gantt",
    "square-check",
    "square-check-big",
    "square-chevron-down",
    "square-chevron-left",
    "square-chevron-right",
    "square-chevron-up",
    "square-chevrons-down",
    "square-chevrons-left",
    "square-chevrons-right",
    "square-chevrons-up",
    "square-code",
    "square-dashed",
    "square-dashed-bottom",
    "square-dashed-bottom-code",
    "square-dashed-kanban",
    "square-dashed-mouse-pointer",
    "square-dashed-plus",
    "square-dashed-search",
    "square-dashed-text",
    "square-dashed-top-solid",
    "square-dashed-x",
    "square-dashed-x-corner",
    "square-dimensions",
    "square-divide",
    "square-dot",
    "square-equal",
    "square-exclamation-point",
    "square-function",
    "square-kanban",
    "square-kanban-plus",
    "square-letter-a",
    "square-letter-b",
    "square-letter-c",
    "square-letter-d",
    "square-letter-e",
    "square-letter-f",
    "square-letter-g",
    "square-letter-h",
    "square-letter-i",
    "square-letter-j",
    "square-letter-k",
    "square-letter-l",
    "square-letter-m",
    "square-letter-n",
    "square-letter-o",
    "square-letter-p",
    "square-letter-p-off",
    "square-letter-q",
    "square-letter-r",
    "square-letter-s",
    "square-letter-t",
    "square-letter-u",
    "square-letter-v",
    "square-letter-w",
    "square-letter-x",
    "square-letter-y",
    "square-letter-z",
    "square-library",
    "square-list",
    "square-menu",
    "square-minus",
    "square-mouse-pointer",
    "square-off",
    "square-padding",
    "square-padding-bottom",
    "square-padding-horizontal",
    "square-padding-left",
    "square-padding-right",
    "square-padding-top",
    "square-padding-vertical",
    "square-pause",
    "square-pen",
    "square-percent",
    "square-pi",
    "square-pilcrow",
    "square-play",
    "square-plus",
    "square-plus-corner",
    "square-power",
    "square-radical",
    "square-round-corner",
    "square-scissors",
    "square-sigma",
    "square-slash",
    "square-sparkles",
    "square-square",
    "square-stack",
    "square-star",
    "square-stop",
    "square-terminal",
    "square-text",
    "square-text-align-bottom-center",
    "square-text-align-bottom-left",
    "square-text-align-bottom-right",
    "square-text-align-middle-center",
    "square-text-align-middle-left",
    "square-text-align-middle-right",
    "square-text-align-top-center",
    "square-text-align-top-left",
    "square-text-align-top-right",
    "square-user",
    "square-user-round",
    "square-x",
    "squares-exclude",
    "squares-intersect",
    "squares-subtract",
    "squares-unite",
    "squircle",
    "squircle-dashed",
    "squirrel",
    "stairs-arrow-down-left",
    "stairs-arrow-up-right",
    "stamp",
    "star",
    "star-check",
    "star-half",
    "star-minus",
    "star-off",
    "star-plus",
    "star-x",
    "steering-wheel",
    "step-back",
    "step-forward",
    "stethoscope",
    "sticker",
    "sticky-note",
    "sticky-note-check",
    "sticky-note-minus",
    "sticky-note-off",
    "sticky-note-plus",
    "sticky-note-x",
    "sticky-notes",
    "stone",
    "store",
    "stretch-horizontal",
    "stretch-vertical",
    "strikethrough",
    "stroke-line-cap-butt",
    "stroke-line-cap-round",
    "stroke-line-cap-square",
    "stroke-line-join-bevel",
    "stroke-line-join-miter",
    "stroke-line-join-round",
    "stroke-width",
    "subscript",
    "summary",
    "sun",
    "sun-dim",
    "sun-medium",
    "sun-moon",
    "sun-snow",
    "sunrise",
    "sunset",
    "superscript",
    "swatch-book",
    "swiss-franc",
    "switch-camera",
    "sword",
    "swords",
    "syringe",
    "table",
    "table-2",
    "table-cells-merge",
    "table-cells-split",
    "table-columns-split",
    "table-of-contents",
    "table-properties",
    "table-rows-split",
    "table-tennis",
    "tablet",
    "tablet-smartphone",
    "tablets",
    "tag",
    "tag-plus",
    "tag-x",
    "tags",
    "tally-1",
    "tally-2",
    "tally-3",
    "tally-4",
    "tally-5",
    "tangent",
    "target",
    "telescope",
    "tennis-ball",
    "tent",
    "tent-tree",
    "terminal",
    "test-tube",
    "test-tube-diagonal",
    "test-tubes",
    "text-align-center",
    "text-align-end",
    "text-align-justify",
    "text-align-justify-center",
    "text-align-justify-end",
    "text-align-justify-start",
    "text-align-start",
    "text-cursor",
    "text-cursor-input",
    "text-initial",
    "text-pen",
    "text-quote",
    "text-search",
    "text-wrap",
    "theater",
    "thermometer",
    "thermometer-snowflake",
    "thermometer-sun",
    "thumbs-down",
    "thumbs-up",
    "tic-tac-toe",
    "ticket",
    "ticket-check",
    "ticket-minus",
    "ticket-percent",
    "ticket-plus",
    "ticket-slash",
    "ticket-x",
    "tickets",
    "tickets-plane",
    "timeline",
    "timer",
    "timer-off",
    "timer-reset",
    "toggle-left",
    "toggle-right",
    "toilet",
    "tombstone",
    "tool-case",
    "toolbox",
    "toothbrush",
    "toothbrush-sparkles",
    "tornado",
    "torus",
    "touchpad",
    "touchpad-off",
    "towel-rack",
    "tower-control",
    "toy-brick",
    "tractor",
    "traffic-cone",
    "trailer",
    "train-front",
    "train-front-tunnel",
    "train-high-speed",
    "train-track",
    "tram-front",
    "transgender",
    "trash",
    "trash-leaf",
    "trash-off",
    "tree-deciduous",
    "tree-palm",
    "tree-pine",
    "trees",
    "trending-down",
    "trending-up",
    "trending-up-down",
    "triangle",
    "triangle-dashed",
    "triangle-exclamation-point",
    "triangle-right",
    "trophy",
    "truck",
    "truck-electric",
    "tube-lotion",
    "turkish-lira",
    "turntable",
    "turtle",
    "tv",
    "tv-minimal",
    "tv-minimal-play",
    "type",
    "type-outline",
    "umbrella",
    "umbrella-off",
    "underline",
    "undo",
    "undo-2",
    "undo-dot",
    "ungroup",
    "university",
    "unplug",
    "upload",
    "usb",
    "usb-c-port",
    "user",
    "user-check",
    "user-cog",
    "user-exclamation-point",
    "user-group",
    "user-key",
    "user-lock",
    "user-minus",
    "user-pen",
    "user-plus",
    "user-round",
    "user-round-arrow-left",
    "user-round-check",
    "user-round-clock",
    "user-round-cog",
    "user-round-exclamation-point",
    "user-round-group",
    "user-round-key",
    "user-round-minus",
    "user-round-pen",
    "user-round-plus",
    "user-round-search",
    "user-round-shield",
    "user-round-star",
    "user-round-stethoscope",
    "user-round-x",
    "user-search",
    "user-shield",
    "user-star",
    "user-x",
    "users",
    "users-collaboration",
    "users-round",
    "users-round-collaboration",
    "utensils",
    "utensils-crossed",
    "utility-pole",
    "van",
    "variable",
    "vault",
    "vector-polygon",
    "vector-square",
    "vegan",
    "venetian-mask",
    "venus",
    "venus-and-mars",
    "vibrate",
    "vibrate-off",
    "video",
    "video-off",
    "videotape",
    "view",
    "virus",
    "virus-off",
    "voicemail",
    "volleyball",
    "volume",
    "volume-1",
    "volume-2",
    "volume-off",
    "volume-x",
    "vote",
    "wallet",
    "wallet-cards",
    "wallet-minimal",
    "wallpaper",
    "wand",
    "wand-sparkles",
    "warehouse",
    "warehouse-waves",
    "washing-machine",
    "watch",
    "waves-arrow-down",
    "waves-arrow-up",
    "waves-horizontal",
    "waves-ladder",
    "waves-vertical",
    "waypoints",
    "webcam",
    "webcam-off",
    "webhook",
    "webhook-off",
    "weight",
    "weight-tilde",
    "wheat",
    "wheat-off",
    "whistle",
    "whole-word",
    "wifi",
    "wifi-cog",
    "wifi-high",
    "wifi-lock",
    "wifi-low",
    "wifi-off",
    "wifi-pen",
    "wifi-sync",
    "wifi-zero",
    "wind",
    "wind-arrow-down",
    "wind-arrow-up",
    "wine",
    "wine-off",
    "workflow",
    "worm",
    "wrench",
    "wrench-off",
    "x",
    "x-line-top",
    "zap",
    "zap-off",
    "zodiac-aquarius",
    "zodiac-aries",
    "zodiac-cancer",
    "zodiac-capricorn",
    "zodiac-gemini",
    "zodiac-leo",
    "zodiac-libra",
    "zodiac-ophiuchus",
    "zodiac-pisces",
    "zodiac-sagittarius",
    "zodiac-scorpio",
    "zodiac-taurus",
    "zodiac-virgo",
    "zoom-in",
    "zoom-out",
];

pub const META: super::IconPackMeta = super::IconPackMeta {
    pack: super::IconPack::Lucide,
    upstream: "https://github.com/lucide-icons/lucide",
    license_id: "ISC",
    icon_count: 2181,
    styles: &["regular"],
};

pub const AArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "a-arrow-down", "regular");
pub const AArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "a-arrow-up", "regular");
pub const ALargeSmall: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "a-large-small", "regular");
pub const Activity: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "activity", "regular");
pub const Ad: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ad", "regular");
pub const AirVent: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "air-vent", "regular");
pub const Airplay: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "airplay", "regular");
pub const AlarmClock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "alarm-clock", "regular");
pub const AlarmClockCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "alarm-clock-check", "regular");
pub const AlarmClockMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "alarm-clock-minus", "regular");
pub const AlarmClockOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "alarm-clock-off", "regular");
pub const AlarmClockPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "alarm-clock-plus", "regular");
pub const AlarmSmoke: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "alarm-smoke", "regular");
pub const AlignCenterHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-center-horizontal", "regular");
pub const AlignCenterVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-center-vertical", "regular");
pub const AlignEndHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-end-horizontal", "regular");
pub const AlignEndVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-end-vertical", "regular");
pub const AlignHorizontalDistributeCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-horizontal-distribute-center", "regular");
pub const AlignHorizontalDistributeEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-horizontal-distribute-end", "regular");
pub const AlignHorizontalDistributeStart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-horizontal-distribute-start", "regular");
pub const AlignHorizontalJustifyCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-horizontal-justify-center", "regular");
pub const AlignHorizontalJustifyEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-horizontal-justify-end", "regular");
pub const AlignHorizontalJustifyStart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-horizontal-justify-start", "regular");
pub const AlignHorizontalSpaceAround: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-horizontal-space-around", "regular");
pub const AlignHorizontalSpaceBetween: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-horizontal-space-between", "regular");
pub const AlignStartHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-start-horizontal", "regular");
pub const AlignStartVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-start-vertical", "regular");
pub const AlignVerticalDistributeCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-vertical-distribute-center", "regular");
pub const AlignVerticalDistributeEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-vertical-distribute-end", "regular");
pub const AlignVerticalDistributeStart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-vertical-distribute-start", "regular");
pub const AlignVerticalJustifyCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-vertical-justify-center", "regular");
pub const AlignVerticalJustifyEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-vertical-justify-end", "regular");
pub const AlignVerticalJustifyStart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-vertical-justify-start", "regular");
pub const AlignVerticalSpaceAround: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-vertical-space-around", "regular");
pub const AlignVerticalSpaceBetween: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "align-vertical-space-between", "regular");
pub const Ambulance: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ambulance", "regular");
pub const Ampersand: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ampersand", "regular");
pub const Ampersands: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ampersands", "regular");
pub const Amphora: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "amphora", "regular");
pub const Anchor: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "anchor", "regular");
pub const Angle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "angle", "regular");
pub const Antenna: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "antenna", "regular");
pub const Anvil: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "anvil", "regular");
pub const Aperture: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "aperture", "regular");
pub const AppWindow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "app-window", "regular");
pub const AppWindowMac: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "app-window-mac", "regular");
pub const AppWindowMacMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "app-window-mac-minus", "regular");
pub const AppWindowMacPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "app-window-mac-plus", "regular");
pub const AppWindowMacX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "app-window-mac-x", "regular");
pub const AppWindowMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "app-window-minus", "regular");
pub const AppWindowPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "app-window-plus", "regular");
pub const AppWindowX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "app-window-x", "regular");
pub const Apple: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "apple", "regular");
pub const Archive: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "archive", "regular");
pub const ArchiveArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "archive-arrow-down", "regular");
pub const ArchiveArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "archive-arrow-up", "regular");
pub const ArchiveX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "archive-x", "regular");
pub const Armchair: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "armchair", "regular");
pub const ArmenianDram: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "armenian-dram", "regular");
pub const ArrowBigDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-big-down", "regular");
pub const ArrowBigDownDash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-big-down-dash", "regular");
pub const ArrowBigLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-big-left", "regular");
pub const ArrowBigLeftDash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-big-left-dash", "regular");
pub const ArrowBigRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-big-right", "regular");
pub const ArrowBigRightDash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-big-right-dash", "regular");
pub const ArrowBigUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-big-up", "regular");
pub const ArrowBigUpDash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-big-up-dash", "regular");
pub const ArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down", "regular");
pub const ArrowDown01: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down-0-1", "regular");
pub const ArrowDown10: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down-1-0", "regular");
pub const ArrowDownAZ: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down-a-z", "regular");
pub const ArrowDownFromLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down-from-line", "regular");
pub const ArrowDownLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down-left", "regular");
pub const ArrowDownNarrowWide: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down-narrow-wide", "regular");
pub const ArrowDownRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down-right", "regular");
pub const ArrowDownToDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down-to-dot", "regular");
pub const ArrowDownToLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down-to-line", "regular");
pub const ArrowDownUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down-up", "regular");
pub const ArrowDownWideNarrow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down-wide-narrow", "regular");
pub const ArrowDownZA: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-down-z-a", "regular");
pub const ArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-left", "regular");
pub const ArrowLeftFromLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-left-from-line", "regular");
pub const ArrowLeftRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-left-right", "regular");
pub const ArrowLeftToLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-left-to-line", "regular");
pub const ArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-right", "regular");
pub const ArrowRightFromLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-right-from-line", "regular");
pub const ArrowRightLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-right-left", "regular");
pub const ArrowRightToLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-right-to-line", "regular");
pub const ArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up", "regular");
pub const ArrowUp01: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up-0-1", "regular");
pub const ArrowUp10: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up-1-0", "regular");
pub const ArrowUpAZ: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up-a-z", "regular");
pub const ArrowUpDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up-down", "regular");
pub const ArrowUpFromDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up-from-dot", "regular");
pub const ArrowUpFromLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up-from-line", "regular");
pub const ArrowUpLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up-left", "regular");
pub const ArrowUpNarrowWide: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up-narrow-wide", "regular");
pub const ArrowUpRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up-right", "regular");
pub const ArrowUpToLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up-to-line", "regular");
pub const ArrowUpWideNarrow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up-wide-narrow", "regular");
pub const ArrowUpZA: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrow-up-z-a", "regular");
pub const ArrowsFromAxisDashedHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrows-from-axis-dashed-horizontal", "regular");
pub const ArrowsFromAxisDashedVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrows-from-axis-dashed-vertical", "regular");
pub const ArrowsFromAxisHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrows-from-axis-horizontal", "regular");
pub const ArrowsFromAxisVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrows-from-axis-vertical", "regular");
pub const ArrowsToAxisDashedHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrows-to-axis-dashed-horizontal", "regular");
pub const ArrowsToAxisDashedVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrows-to-axis-dashed-vertical", "regular");
pub const ArrowsToAxisHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrows-to-axis-horizontal", "regular");
pub const ArrowsToAxisVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrows-to-axis-vertical", "regular");
pub const ArrowsUpFromLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "arrows-up-from-line", "regular");
pub const Asterisk: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "asterisk", "regular");
pub const Asterism: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "asterism", "regular");
pub const Astroid: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "astroid", "regular");
pub const AtSign: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "at-sign", "regular");
pub const Atom: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "atom", "regular");
pub const AudioLines: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "audio-lines", "regular");
pub const AudioLinesOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "audio-lines-off", "regular");
pub const AudioLinesX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "audio-lines-x", "regular");
pub const AudioWaveform: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "audio-waveform", "regular");
pub const Avocado: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "avocado", "regular");
pub const Award: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "award", "regular");
pub const Axe: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "axe", "regular");
pub const Axis3d: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "axis-3d", "regular");
pub const AzerbaijaniManat: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "azerbaijani-manat", "regular");
pub const Baby: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "baby", "regular");
pub const Backpack: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "backpack", "regular");
pub const Bacon: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bacon", "regular");
pub const Badge: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge", "regular");
pub const BadgeCent: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-cent", "regular");
pub const BadgeCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-check", "regular");
pub const BadgeDollarSign: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-dollar-sign", "regular");
pub const BadgeEuro: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-euro", "regular");
pub const BadgeExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-exclamation-point", "regular");
pub const BadgeIndianRupee: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-indian-rupee", "regular");
pub const BadgeInfo: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-info", "regular");
pub const BadgeJapaneseYen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-japanese-yen", "regular");
pub const BadgeMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-minus", "regular");
pub const BadgePercent: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-percent", "regular");
pub const BadgePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-plus", "regular");
pub const BadgePoundSterling: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-pound-sterling", "regular");
pub const BadgeQuestionMark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-question-mark", "regular");
pub const BadgeRussianRuble: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-russian-ruble", "regular");
pub const BadgeSwissFranc: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-swiss-franc", "regular");
pub const BadgeTurkishLira: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-turkish-lira", "regular");
pub const BadgeX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "badge-x", "regular");
pub const BaggageClaim: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "baggage-claim", "regular");
pub const Balcony: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "balcony", "regular");
pub const BallWave: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ball-wave", "regular");
pub const Balloon: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "balloon", "regular");
pub const Ban: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ban", "regular");
pub const Banana: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "banana", "regular");
pub const Bandage: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bandage", "regular");
pub const BangladeshiTaka: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bangladeshi-taka", "regular");
pub const Banknote: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "banknote", "regular");
pub const BanknoteArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "banknote-arrow-down", "regular");
pub const BanknoteArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "banknote-arrow-up", "regular");
pub const BanknoteCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "banknote-check", "regular");
pub const BanknoteX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "banknote-x", "regular");
pub const Barcode: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "barcode", "regular");
pub const Barrel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "barrel", "regular");
pub const Baseball: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "baseball", "regular");
pub const Baseline: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "baseline", "regular");
pub const Basketball: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "basketball", "regular");
pub const Bath: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bath", "regular");
pub const Battery: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "battery", "regular");
pub const BatteryCharging: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "battery-charging", "regular");
pub const BatteryExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "battery-exclamation-point", "regular");
pub const BatteryFull: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "battery-full", "regular");
pub const BatteryLow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "battery-low", "regular");
pub const BatteryMedium: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "battery-medium", "regular");
pub const BatteryPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "battery-plus", "regular");
pub const BeachBall: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "beach-ball", "regular");
pub const Beaker: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "beaker", "regular");
pub const Bean: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bean", "regular");
pub const BeanOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bean-off", "regular");
pub const Bed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bed", "regular");
pub const BedDouble: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bed-double", "regular");
pub const BedSingle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bed-single", "regular");
pub const Beef: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "beef", "regular");
pub const BeefOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "beef-off", "regular");
pub const Beer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "beer", "regular");
pub const BeerOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "beer-off", "regular");
pub const BelarusianRuble: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "belarusian-ruble", "regular");
pub const Bell: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bell", "regular");
pub const BellCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bell-check", "regular");
pub const BellDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bell-dot", "regular");
pub const BellElectric: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bell-electric", "regular");
pub const BellMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bell-minus", "regular");
pub const BellOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bell-off", "regular");
pub const BellPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bell-plus", "regular");
pub const BellRing: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bell-ring", "regular");
pub const BetweenHorizontalEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "between-horizontal-end", "regular");
pub const BetweenHorizontalStart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "between-horizontal-start", "regular");
pub const BetweenVerticalEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "between-vertical-end", "regular");
pub const BetweenVerticalStart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "between-vertical-start", "regular");
pub const BicepsFlexed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "biceps-flexed", "regular");
pub const Binary: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "binary", "regular");
pub const Binoculars: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "binoculars", "regular");
pub const Biohazard: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "biohazard", "regular");
pub const Bird: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bird", "regular");
pub const Birdhouse: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "birdhouse", "regular");
pub const Bitcoin: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bitcoin", "regular");
pub const Blend: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "blend", "regular");
pub const Blender: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "blender", "regular");
pub const Blinds: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "blinds", "regular");
pub const Blocks: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "blocks", "regular");
pub const Bluetooth: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bluetooth", "regular");
pub const BluetoothConnected: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bluetooth-connected", "regular");
pub const BluetoothOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bluetooth-off", "regular");
pub const BluetoothSearching: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bluetooth-searching", "regular");
pub const Bolt: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bolt", "regular");
pub const Bomb: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bomb", "regular");
pub const Bone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bone", "regular");
pub const BoneFracture: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bone-fracture", "regular");
pub const Book: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book", "regular");
pub const BookA: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-a", "regular");
pub const BookAudio: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-audio", "regular");
pub const BookBookmark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-bookmark", "regular");
pub const BookCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-check", "regular");
pub const BookCopy: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-copy", "regular");
pub const BookDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-dashed", "regular");
pub const BookDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-down", "regular");
pub const BookExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-exclamation-point", "regular");
pub const BookHeadphones: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-headphones", "regular");
pub const BookHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-heart", "regular");
pub const BookImage: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-image", "regular");
pub const BookKey: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-key", "regular");
pub const BookLock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-lock", "regular");
pub const BookMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-minus", "regular");
pub const BookOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-open", "regular");
pub const BookOpenCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-open-check", "regular");
pub const BookOpenText: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-open-text", "regular");
pub const BookPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-plus", "regular");
pub const BookSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-search", "regular");
pub const BookText: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-text", "regular");
pub const BookType: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-type", "regular");
pub const BookUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-up", "regular");
pub const BookUp2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-up-2", "regular");
pub const BookUser: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-user", "regular");
pub const BookX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "book-x", "regular");
pub const Bookmark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bookmark", "regular");
pub const BookmarkCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bookmark-check", "regular");
pub const BookmarkMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bookmark-minus", "regular");
pub const BookmarkOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bookmark-off", "regular");
pub const BookmarkPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bookmark-plus", "regular");
pub const BookmarkX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bookmark-x", "regular");
pub const BoomBox: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "boom-box", "regular");
pub const Bot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bot", "regular");
pub const BotCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bot-check", "regular");
pub const BotMessageSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bot-message-square", "regular");
pub const BotMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bot-minus", "regular");
pub const BotOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bot-off", "regular");
pub const BotPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bot-plus", "regular");
pub const BotX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bot-x", "regular");
pub const BottleWine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bottle-wine", "regular");
pub const BowArrow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bow-arrow", "regular");
pub const BowlChopsticks: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bowl-chopsticks", "regular");
pub const Bowling: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bowling", "regular");
pub const Box: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "box", "regular");
pub const BoxDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "box-dashed", "regular");
pub const Boxes: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "boxes", "regular");
pub const BoxesLinked: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "boxes-linked", "regular");
pub const BoxingGlove: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "boxing-glove", "regular");
pub const Braces: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "braces", "regular");
pub const BracesSigma: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "braces-sigma", "regular");
pub const Brackets: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "brackets", "regular");
pub const Brain: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "brain", "regular");
pub const BrainCircuit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "brain-circuit", "regular");
pub const BrainCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "brain-cog", "regular");
pub const BrainOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "brain-off", "regular");
pub const BrickWall: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "brick-wall", "regular");
pub const BrickWallFire: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "brick-wall-fire", "regular");
pub const BrickWallShield: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "brick-wall-shield", "regular");
pub const Bridge: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bridge", "regular");
pub const Briefcase: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "briefcase", "regular");
pub const BriefcaseBusiness: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "briefcase-business", "regular");
pub const BriefcaseConveyorBelt: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "briefcase-conveyor-belt", "regular");
pub const BriefcaseMedical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "briefcase-medical", "regular");
pub const BriefcasePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "briefcase-plus", "regular");
pub const BringToFront: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bring-to-front", "regular");
pub const Broccoli: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "broccoli", "regular");
pub const Broom: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "broom", "regular");
pub const BroomSparkles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "broom-sparkles", "regular");
pub const Brush: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "brush", "regular");
pub const BrushCleaning: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "brush-cleaning", "regular");
pub const Bubbles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bubbles", "regular");
pub const Bug: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bug", "regular");
pub const BugOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bug-off", "regular");
pub const BugPlay: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bug-play", "regular");
pub const BugStop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bug-stop", "regular");
pub const BugX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bug-x", "regular");
pub const Building: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "building", "regular");
pub const BuildingComplex: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "building-complex", "regular");
pub const BuildingComplexPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "building-complex-plus", "regular");
pub const Bus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bus", "regular");
pub const BusFront: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "bus-front", "regular");
pub const Cable: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cable", "regular");
pub const CableCar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cable-car", "regular");
pub const Cake: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cake", "regular");
pub const CakeSlice: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cake-slice", "regular");
pub const Calculator: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calculator", "regular");
pub const Calendar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar", "regular");
pub const Calendar1: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-1", "regular");
pub const CalendarArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-arrow-down", "regular");
pub const CalendarArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-arrow-left", "regular");
pub const CalendarArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-arrow-right", "regular");
pub const CalendarArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-arrow-up", "regular");
pub const CalendarCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-check", "regular");
pub const CalendarCheck2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-check-2", "regular");
pub const CalendarChevronsLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-chevrons-left", "regular");
pub const CalendarChevronsRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-chevrons-right", "regular");
pub const CalendarClock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-clock", "regular");
pub const CalendarCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-cog", "regular");
pub const CalendarDays: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-days", "regular");
pub const CalendarFold: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-fold", "regular");
pub const CalendarHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-heart", "regular");
pub const CalendarMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-minus", "regular");
pub const CalendarMinus2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-minus-2", "regular");
pub const CalendarOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-off", "regular");
pub const CalendarPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-plus", "regular");
pub const CalendarPlus2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-plus-2", "regular");
pub const CalendarRange: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-range", "regular");
pub const CalendarRss: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-rss", "regular");
pub const CalendarSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-search", "regular");
pub const CalendarSync: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-sync", "regular");
pub const CalendarX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-x", "regular");
pub const CalendarX2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendar-x-2", "regular");
pub const Calendars: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "calendars", "regular");
pub const Camcorder: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "camcorder", "regular");
pub const CamcorderOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "camcorder-off", "regular");
pub const Camera: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "camera", "regular");
pub const CameraOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "camera-off", "regular");
pub const Can: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "can", "regular");
pub const CanSoda: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "can-soda", "regular");
pub const Candy: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "candy", "regular");
pub const CandyCane: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "candy-cane", "regular");
pub const CandyOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "candy-off", "regular");
pub const Cannabis: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cannabis", "regular");
pub const CannabisOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cannabis-off", "regular");
pub const Cap: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cap", "regular");
pub const Captions: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "captions", "regular");
pub const CaptionsOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "captions-off", "regular");
pub const Car: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "car", "regular");
pub const CarBattery: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "car-battery", "regular");
pub const CarFront: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "car-front", "regular");
pub const CarTaxiFront: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "car-taxi-front", "regular");
pub const Caravan: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "caravan", "regular");
pub const CardSim: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "card-sim", "regular");
pub const CaretsFromAxisDashedHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "carets-from-axis-dashed-horizontal", "regular");
pub const CaretsFromAxisDashedVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "carets-from-axis-dashed-vertical", "regular");
pub const CaretsFromAxisHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "carets-from-axis-horizontal", "regular");
pub const CaretsFromAxisVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "carets-from-axis-vertical", "regular");
pub const CaretsToAxisDashedHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "carets-to-axis-dashed-horizontal", "regular");
pub const CaretsToAxisDashedVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "carets-to-axis-dashed-vertical", "regular");
pub const CaretsToAxisHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "carets-to-axis-horizontal", "regular");
pub const CaretsToAxisVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "carets-to-axis-vertical", "regular");
pub const Carrot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "carrot", "regular");
pub const Carton: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "carton", "regular");
pub const CartonOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "carton-off", "regular");
pub const CaseLower: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "case-lower", "regular");
pub const CaseSensitive: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "case-sensitive", "regular");
pub const CaseUpper: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "case-upper", "regular");
pub const CassetteTape: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cassette-tape", "regular");
pub const Cast: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cast", "regular");
pub const Castle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "castle", "regular");
pub const Cat: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cat", "regular");
pub const Cctv: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cctv", "regular");
pub const CctvOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cctv-off", "regular");
pub const Certificate: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "certificate", "regular");
pub const ChartArea: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-area", "regular");
pub const ChartBar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-bar", "regular");
pub const ChartBarBig: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-bar-big", "regular");
pub const ChartBarDecreasing: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-bar-decreasing", "regular");
pub const ChartBarIncreasing: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-bar-increasing", "regular");
pub const ChartBarStacked: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-bar-stacked", "regular");
pub const ChartBellCurve: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-bell-curve", "regular");
pub const ChartCandlestick: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-candlestick", "regular");
pub const ChartColumn: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-column", "regular");
pub const ChartColumnBig: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-column-big", "regular");
pub const ChartColumnDecreasing: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-column-decreasing", "regular");
pub const ChartColumnIncreasing: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-column-increasing", "regular");
pub const ChartColumnStacked: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-column-stacked", "regular");
pub const ChartGantt: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-gantt", "regular");
pub const ChartLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-line", "regular");
pub const ChartNetwork: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-network", "regular");
pub const ChartNoAxesColumn: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-no-axes-column", "regular");
pub const ChartNoAxesColumnDecreasing: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-no-axes-column-decreasing", "regular");
pub const ChartNoAxesColumnIncreasing: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-no-axes-column-increasing", "regular");
pub const ChartNoAxesCombined: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-no-axes-combined", "regular");
pub const ChartNoAxesGantt: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-no-axes-gantt", "regular");
pub const ChartPie: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-pie", "regular");
pub const ChartQuadrant: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-quadrant", "regular");
pub const ChartRadar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-radar", "regular");
pub const ChartScatter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-scatter", "regular");
pub const ChartSpline: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chart-spline", "regular");
pub const Check: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "check", "regular");
pub const CheckCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "check-check", "regular");
pub const CheckLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "check-line", "regular");
pub const Cheese: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cheese", "regular");
pub const ChefHat: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chef-hat", "regular");
pub const Cherry: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cherry", "regular");
pub const ChessBishop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chess-bishop", "regular");
pub const ChessKing: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chess-king", "regular");
pub const ChessKnight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chess-knight", "regular");
pub const ChessPawn: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chess-pawn", "regular");
pub const ChessQueen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chess-queen", "regular");
pub const ChessRook: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chess-rook", "regular");
pub const ChevronDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevron-down", "regular");
pub const ChevronFirst: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevron-first", "regular");
pub const ChevronLast: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevron-last", "regular");
pub const ChevronLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevron-left", "regular");
pub const ChevronRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevron-right", "regular");
pub const ChevronUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevron-up", "regular");
pub const ChevronsDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-down", "regular");
pub const ChevronsDownUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-down-up", "regular");
pub const ChevronsDownUpOffset: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-down-up-offset", "regular");
pub const ChevronsFromAxisDashedHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-from-axis-dashed-horizontal", "regular");
pub const ChevronsFromAxisDashedVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-from-axis-dashed-vertical", "regular");
pub const ChevronsFromAxisHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-from-axis-horizontal", "regular");
pub const ChevronsFromAxisVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-from-axis-vertical", "regular");
pub const ChevronsLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-left", "regular");
pub const ChevronsLeftRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-left-right", "regular");
pub const ChevronsLeftRightEllipsis: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-left-right-ellipsis", "regular");
pub const ChevronsRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-right", "regular");
pub const ChevronsRightLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-right-left", "regular");
pub const ChevronsRightLeftOffset: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-right-left-offset", "regular");
pub const ChevronsToAxisDashedHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-to-axis-dashed-horizontal", "regular");
pub const ChevronsToAxisDashedVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-to-axis-dashed-vertical", "regular");
pub const ChevronsToAxisHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-to-axis-horizontal", "regular");
pub const ChevronsToAxisVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-to-axis-vertical", "regular");
pub const ChevronsUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-up", "regular");
pub const ChevronsUpDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chevrons-up-down", "regular");
pub const ChocolateBar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "chocolate-bar", "regular");
pub const Church: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "church", "regular");
pub const Cigarette: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cigarette", "regular");
pub const CigaretteOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cigarette-off", "regular");
pub const Cinema: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cinema", "regular");
pub const Circle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle", "regular");
pub const CircleArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-arrow-down", "regular");
pub const CircleArrowDownLeftExit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-arrow-down-left-exit", "regular");
pub const CircleArrowDownRightExit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-arrow-down-right-exit", "regular");
pub const CircleArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-arrow-left", "regular");
pub const CircleArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-arrow-right", "regular");
pub const CircleArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-arrow-up", "regular");
pub const CircleArrowUpLeftExit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-arrow-up-left-exit", "regular");
pub const CircleArrowUpRightExit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-arrow-up-right-exit", "regular");
pub const CircleBounce: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-bounce", "regular");
pub const CircleCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-check", "regular");
pub const CircleCheckBig: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-check-big", "regular");
pub const CircleChevronDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-chevron-down", "regular");
pub const CircleChevronLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-chevron-left", "regular");
pub const CircleChevronRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-chevron-right", "regular");
pub const CircleChevronUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-chevron-up", "regular");
pub const CircleChevronsDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-chevrons-down", "regular");
pub const CircleChevronsLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-chevrons-left", "regular");
pub const CircleChevronsRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-chevrons-right", "regular");
pub const CircleChevronsUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-chevrons-up", "regular");
pub const CircleDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-dashed", "regular");
pub const CircleDashedCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-dashed-check", "regular");
pub const CircleDivide: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-divide", "regular");
pub const CircleDollarSign: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-dollar-sign", "regular");
pub const CircleDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-dot", "regular");
pub const CircleDotDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-dot-dashed", "regular");
pub const CircleEllipsis: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-ellipsis", "regular");
pub const CircleEqual: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-equal", "regular");
pub const CircleEuro: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-euro", "regular");
pub const CircleExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-exclamation-point", "regular");
pub const CircleFadingArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-fading-arrow-up", "regular");
pub const CircleFadingCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-fading-check", "regular");
pub const CircleFadingPlay: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-fading-play", "regular");
pub const CircleFadingPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-fading-plus", "regular");
pub const CircleGauge: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-gauge", "regular");
pub const CircleLetterA: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-a", "regular");
pub const CircleLetterB: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-b", "regular");
pub const CircleLetterC: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-c", "regular");
pub const CircleLetterD: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-d", "regular");
pub const CircleLetterE: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-e", "regular");
pub const CircleLetterF: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-f", "regular");
pub const CircleLetterG: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-g", "regular");
pub const CircleLetterH: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-h", "regular");
pub const CircleLetterI: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-i", "regular");
pub const CircleLetterJ: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-j", "regular");
pub const CircleLetterK: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-k", "regular");
pub const CircleLetterL: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-l", "regular");
pub const CircleLetterM: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-m", "regular");
pub const CircleLetterN: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-n", "regular");
pub const CircleLetterO: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-o", "regular");
pub const CircleLetterP: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-p", "regular");
pub const CircleLetterPOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-p-off", "regular");
pub const CircleLetterQ: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-q", "regular");
pub const CircleLetterR: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-r", "regular");
pub const CircleLetterS: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-s", "regular");
pub const CircleLetterT: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-t", "regular");
pub const CircleLetterU: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-u", "regular");
pub const CircleLetterV: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-v", "regular");
pub const CircleLetterW: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-w", "regular");
pub const CircleLetterX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-x", "regular");
pub const CircleLetterY: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-y", "regular");
pub const CircleLetterZ: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-letter-z", "regular");
pub const CircleList: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-list", "regular");
pub const CircleMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-minus", "regular");
pub const CircleOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-off", "regular");
pub const CirclePause: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-pause", "regular");
pub const CirclePercent: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-percent", "regular");
pub const CirclePersonArmsSpread: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-person-arms-spread", "regular");
pub const CirclePile: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-pile", "regular");
pub const CirclePlay: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-play", "regular");
pub const CirclePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-plus", "regular");
pub const CirclePoundSterling: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-pound-sterling", "regular");
pub const CirclePower: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-power", "regular");
pub const CircleQuestionMark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-question-mark", "regular");
pub const CircleSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-slash", "regular");
pub const CircleSlash2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-slash-2", "regular");
pub const CircleSmall: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-small", "regular");
pub const CircleSpeedLines: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-speed-lines", "regular");
pub const CircleStar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-star", "regular");
pub const CircleStop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-stop", "regular");
pub const CircleUser: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-user", "regular");
pub const CircleUserRound: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-user-round", "regular");
pub const CircleX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circle-x", "regular");
pub const CircuitBoard: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "circuit-board", "regular");
pub const Citrus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "citrus", "regular");
pub const Clapperboard: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clapperboard", "regular");
pub const ClefAlto: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clef-alto", "regular");
pub const ClefBass: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clef-bass", "regular");
pub const ClefTreble: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clef-treble", "regular");
pub const Clipboard: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clipboard", "regular");
pub const ClipboardCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clipboard-check", "regular");
pub const ClipboardClock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clipboard-clock", "regular");
pub const ClipboardCopy: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clipboard-copy", "regular");
pub const ClipboardList: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clipboard-list", "regular");
pub const ClipboardMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clipboard-minus", "regular");
pub const ClipboardPaste: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clipboard-paste", "regular");
pub const ClipboardPen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clipboard-pen", "regular");
pub const ClipboardPenLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clipboard-pen-line", "regular");
pub const ClipboardPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clipboard-plus", "regular");
pub const ClipboardType: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clipboard-type", "regular");
pub const ClipboardX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clipboard-x", "regular");
pub const Clock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock", "regular");
pub const Clock1: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-1", "regular");
pub const Clock10: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-10", "regular");
pub const Clock11: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-11", "regular");
pub const Clock12: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-12", "regular");
pub const Clock2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-2", "regular");
pub const Clock3: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-3", "regular");
pub const Clock4: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-4", "regular");
pub const Clock5: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-5", "regular");
pub const Clock6: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-6", "regular");
pub const Clock7: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-7", "regular");
pub const Clock8: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-8", "regular");
pub const Clock9: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-9", "regular");
pub const ClockArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-arrow-down", "regular");
pub const ClockArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-arrow-left", "regular");
pub const ClockArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-arrow-right", "regular");
pub const ClockArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-arrow-up", "regular");
pub const ClockCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-check", "regular");
pub const ClockExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-exclamation-point", "regular");
pub const ClockFading: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-fading", "regular");
pub const ClockPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clock-plus", "regular");
pub const ClosedCaption: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "closed-caption", "regular");
pub const Cloud: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud", "regular");
pub const CloudBackup: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-backup", "regular");
pub const CloudCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-check", "regular");
pub const CloudCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-cog", "regular");
pub const CloudDownload: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-download", "regular");
pub const CloudDrizzle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-drizzle", "regular");
pub const CloudExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-exclamation-point", "regular");
pub const CloudFog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-fog", "regular");
pub const CloudHail: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-hail", "regular");
pub const CloudLightning: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-lightning", "regular");
pub const CloudMoon: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-moon", "regular");
pub const CloudMoonRain: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-moon-rain", "regular");
pub const CloudOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-off", "regular");
pub const CloudRain: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-rain", "regular");
pub const CloudRainWind: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-rain-wind", "regular");
pub const CloudSnow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-snow", "regular");
pub const CloudSun: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-sun", "regular");
pub const CloudSunRain: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-sun-rain", "regular");
pub const CloudSync: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-sync", "regular");
pub const CloudUpload: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloud-upload", "regular");
pub const Cloudy: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cloudy", "regular");
pub const Clover: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "clover", "regular");
pub const Club: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "club", "regular");
pub const Code: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "code", "regular");
pub const CodeXml: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "code-xml", "regular");
pub const Coffee: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "coffee", "regular");
pub const Cog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cog", "regular");
pub const Coins: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "coins", "regular");
pub const Columns2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "columns-2", "regular");
pub const Columns2PlusLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "columns-2-plus-left", "regular");
pub const Columns2PlusRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "columns-2-plus-right", "regular");
pub const Columns3: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "columns-3", "regular");
pub const Columns3Cog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "columns-3-cog", "regular");
pub const Columns4: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "columns-4", "regular");
pub const Combine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "combine", "regular");
pub const Command: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "command", "regular");
pub const Compass: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "compass", "regular");
pub const Component: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "component", "regular");
pub const Computer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "computer", "regular");
pub const ConciergeBell: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "concierge-bell", "regular");
pub const Cone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cone", "regular");
pub const Construction: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "construction", "regular");
pub const Contact: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "contact", "regular");
pub const ContactRound: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "contact-round", "regular");
pub const Container: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "container", "regular");
pub const Contrast: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "contrast", "regular");
pub const Cookie: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cookie", "regular");
pub const CookingPot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cooking-pot", "regular");
pub const Copy: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "copy", "regular");
pub const CopyCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "copy-check", "regular");
pub const CopyMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "copy-minus", "regular");
pub const CopyPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "copy-plus", "regular");
pub const CopySlash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "copy-slash", "regular");
pub const CopyX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "copy-x", "regular");
pub const Copyleft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "copyleft", "regular");
pub const CornerDownLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "corner-down-left", "regular");
pub const CornerDownRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "corner-down-right", "regular");
pub const CornerLeftDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "corner-left-down", "regular");
pub const CornerLeftUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "corner-left-up", "regular");
pub const CornerRightDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "corner-right-down", "regular");
pub const CornerRightUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "corner-right-up", "regular");
pub const CornerUpLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "corner-up-left", "regular");
pub const CornerUpRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "corner-up-right", "regular");
pub const Cpu: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cpu", "regular");
pub const CpuAi: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cpu-ai", "regular");
pub const CreativeCommons: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "creative-commons", "regular");
pub const CreditCard: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "credit-card", "regular");
pub const CreditCardCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "credit-card-check", "regular");
pub const CreditCardMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "credit-card-minus", "regular");
pub const CreditCardPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "credit-card-plus", "regular");
pub const CreditCardReader: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "credit-card-reader", "regular");
pub const CreditCardX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "credit-card-x", "regular");
pub const Croissant: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "croissant", "regular");
pub const Crop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "crop", "regular");
pub const Cross: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cross", "regular");
pub const Crosshair: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "crosshair", "regular");
pub const Crown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "crown", "regular");
pub const Cuboid: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cuboid", "regular");
pub const CupSoda: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cup-soda", "regular");
pub const Cupcake: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cupcake", "regular");
pub const Currency: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "currency", "regular");
pub const Cylinder: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "cylinder", "regular");
pub const Dam: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dam", "regular");
pub const Database: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "database", "regular");
pub const DatabaseArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "database-arrow-down", "regular");
pub const DatabaseArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "database-arrow-up", "regular");
pub const DatabaseBackup: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "database-backup", "regular");
pub const DatabaseCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "database-check", "regular");
pub const DatabaseCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "database-cog", "regular");
pub const DatabaseMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "database-minus", "regular");
pub const DatabasePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "database-plus", "regular");
pub const DatabaseSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "database-search", "regular");
pub const DatabaseX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "database-x", "regular");
pub const DatabaseZap: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "database-zap", "regular");
pub const DecimalsArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "decimals-arrow-left", "regular");
pub const DecimalsArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "decimals-arrow-right", "regular");
pub const Delete: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "delete", "regular");
pub const Dessert: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dessert", "regular");
pub const DiagramFlowHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "diagram-flow-horizontal", "regular");
pub const DiagramFlowVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "diagram-flow-vertical", "regular");
pub const DiagramSankey: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "diagram-sankey", "regular");
pub const Diameter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "diameter", "regular");
pub const Diamond: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "diamond", "regular");
pub const DiamondMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "diamond-minus", "regular");
pub const DiamondPercent: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "diamond-percent", "regular");
pub const DiamondPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "diamond-plus", "regular");
pub const Dice1: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dice-1", "regular");
pub const Dice2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dice-2", "regular");
pub const Dice3: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dice-3", "regular");
pub const Dice4: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dice-4", "regular");
pub const Dice5: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dice-5", "regular");
pub const Dice6: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dice-6", "regular");
pub const Dices: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dices", "regular");
pub const Diff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "diff", "regular");
pub const Disc: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "disc", "regular");
pub const Disc2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "disc-2", "regular");
pub const Disc3: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "disc-3", "regular");
pub const DiscAlbum: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "disc-album", "regular");
pub const DisplayPort: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "display-port", "regular");
pub const Divide: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "divide", "regular");
pub const Dna: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dna", "regular");
pub const DnaOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dna-off", "regular");
pub const Dock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dock", "regular");
pub const Dog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dog", "regular");
pub const Doghouse: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "doghouse", "regular");
pub const DollarSign: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dollar-sign", "regular");
pub const Dome: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dome", "regular");
pub const Donut: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "donut", "regular");
pub const DoorClosed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "door-closed", "regular");
pub const DoorClosedCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "door-closed-cog", "regular");
pub const DoorClosedLocked: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "door-closed-locked", "regular");
pub const DoorClosedPackage: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "door-closed-package", "regular");
pub const DoorOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "door-open", "regular");
pub const DoorStairwell: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "door-stairwell", "regular");
pub const Dot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dot", "regular");
pub const Download: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "download", "regular");
pub const DraftingCompass: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "drafting-compass", "regular");
pub const Drama: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "drama", "regular");
pub const Drill: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "drill", "regular");
pub const Drone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "drone", "regular");
pub const Droplet: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "droplet", "regular");
pub const DropletOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "droplet-off", "regular");
pub const Droplets: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "droplets", "regular");
pub const Drum: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "drum", "regular");
pub const Drumstick: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "drumstick", "regular");
pub const Dumbbell: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "dumbbell", "regular");
pub const Ear: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ear", "regular");
pub const EarOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ear-off", "regular");
pub const Earbuds: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "earbuds", "regular");
pub const EarbudsOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "earbuds-off", "regular");
pub const Earth: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "earth", "regular");
pub const EarthLock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "earth-lock", "regular");
pub const Eclipse: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "eclipse", "regular");
pub const Egg: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "egg", "regular");
pub const EggFried: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "egg-fried", "regular");
pub const EggOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "egg-off", "regular");
pub const EighthNote: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "eighth-note", "regular");
pub const EighthNotes: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "eighth-notes", "regular");
pub const Eject: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "eject", "regular");
pub const Elevator: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "elevator", "regular");
pub const Ellipse: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ellipse", "regular");
pub const Ellipsis: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ellipsis", "regular");
pub const EllipsisVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ellipsis-vertical", "regular");
pub const EmiratiDirham: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "emirati-dirham", "regular");
pub const Engine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "engine", "regular");
pub const Equal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "equal", "regular");
pub const EqualApproximately: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "equal-approximately", "regular");
pub const EqualApproximatelyNot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "equal-approximately-not", "regular");
pub const EqualNot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "equal-not", "regular");
pub const Eraser: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "eraser", "regular");
pub const EthernetPort: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ethernet-port", "regular");
pub const Euro: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "euro", "regular");
pub const EvCharger: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ev-charger", "regular");
pub const ExclamationMark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "exclamation-mark", "regular");
pub const Expand: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "expand", "regular");
pub const ExternalLink: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "external-link", "regular");
pub const Eye: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "eye", "regular");
pub const EyeClosed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "eye-closed", "regular");
pub const EyeDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "eye-dashed", "regular");
pub const EyeOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "eye-off", "regular");
pub const FaceAngry: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "face-angry", "regular");
pub const FaceExpressionless: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "face-expressionless", "regular");
pub const FaceGrinning: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "face-grinning", "regular");
pub const FaceNeutral: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "face-neutral", "regular");
pub const FaceSlightlyFrowning: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "face-slightly-frowning", "regular");
pub const FaceSlightlySmiling: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "face-slightly-smiling", "regular");
pub const FaceSlightlySmilingPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "face-slightly-smiling-plus", "regular");
pub const Factory: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "factory", "regular");
pub const Fan: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "fan", "regular");
pub const FastForward: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "fast-forward", "regular");
pub const Faucet: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "faucet", "regular");
pub const Feather: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "feather", "regular");
pub const Fence: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "fence", "regular");
pub const FerrisWheel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ferris-wheel", "regular");
pub const File: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file", "regular");
pub const FileArchive: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-archive", "regular");
pub const FileAxis3d: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-axis-3d", "regular");
pub const FileBadge: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-badge", "regular");
pub const FileBox: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-box", "regular");
pub const FileBraces: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-braces", "regular");
pub const FileBracesCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-braces-corner", "regular");
pub const FileChartColumn: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-chart-column", "regular");
pub const FileChartColumnIncreasing: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-chart-column-increasing", "regular");
pub const FileChartLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-chart-line", "regular");
pub const FileChartPie: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-chart-pie", "regular");
pub const FileCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-check", "regular");
pub const FileCheckCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-check-corner", "regular");
pub const FileClock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-clock", "regular");
pub const FileCode: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-code", "regular");
pub const FileCodeCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-code-corner", "regular");
pub const FileCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-cog", "regular");
pub const FileDatabase: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-database", "regular");
pub const FileDiff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-diff", "regular");
pub const FileDigit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-digit", "regular");
pub const FileDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-down", "regular");
pub const FileExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-exclamation-point", "regular");
pub const FileHeadphone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-headphone", "regular");
pub const FileHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-heart", "regular");
pub const FileImage: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-image", "regular");
pub const FileInput: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-input", "regular");
pub const FileKey: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-key", "regular");
pub const FileLock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-lock", "regular");
pub const FileMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-minus", "regular");
pub const FileMinusCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-minus-corner", "regular");
pub const FileMusic: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-music", "regular");
pub const FileOutput: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-output", "regular");
pub const FilePen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-pen", "regular");
pub const FilePenLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-pen-line", "regular");
pub const FilePlay: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-play", "regular");
pub const FilePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-plus", "regular");
pub const FilePlusCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-plus-corner", "regular");
pub const FileQuestionMark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-question-mark", "regular");
pub const FileScan: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-scan", "regular");
pub const FileSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-search", "regular");
pub const FileSearchCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-search-corner", "regular");
pub const FileSignal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-signal", "regular");
pub const FileSliders: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-sliders", "regular");
pub const FileSpreadsheet: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-spreadsheet", "regular");
pub const FileStack: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-stack", "regular");
pub const FileSymlink: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-symlink", "regular");
pub const FileTerminal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-terminal", "regular");
pub const FileText: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-text", "regular");
pub const FileTextSparkles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-text-sparkles", "regular");
pub const FileType: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-type", "regular");
pub const FileTypeCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-type-corner", "regular");
pub const FileUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-up", "regular");
pub const FileUser: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-user", "regular");
pub const FileVideoCamera: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-video-camera", "regular");
pub const FileVolume: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-volume", "regular");
pub const FileX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-x", "regular");
pub const FileXCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "file-x-corner", "regular");
pub const Files: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "files", "regular");
pub const Film: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "film", "regular");
pub const FingerprintPattern: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "fingerprint-pattern", "regular");
pub const FireExtinguisher: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "fire-extinguisher", "regular");
pub const Fish: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "fish", "regular");
pub const FishOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "fish-off", "regular");
pub const FishSymbol: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "fish-symbol", "regular");
pub const FishingHook: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "fishing-hook", "regular");
pub const FishingRod: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "fishing-rod", "regular");
pub const Flag: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flag", "regular");
pub const FlagOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flag-off", "regular");
pub const FlagTriangleLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flag-triangle-left", "regular");
pub const FlagTriangleRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flag-triangle-right", "regular");
pub const Flame: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flame", "regular");
pub const FlameKindling: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flame-kindling", "regular");
pub const Flashlight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flashlight", "regular");
pub const FlashlightOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flashlight-off", "regular");
pub const FlaskConical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flask-conical", "regular");
pub const FlaskConicalOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flask-conical-off", "regular");
pub const FlaskRound: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flask-round", "regular");
pub const Flower: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flower", "regular");
pub const Flower2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "flower-2", "regular");
pub const Focus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "focus", "regular");
pub const Folder: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder", "regular");
pub const FolderArchive: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-archive", "regular");
pub const FolderBookmark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-bookmark", "regular");
pub const FolderCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-check", "regular");
pub const FolderClock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-clock", "regular");
pub const FolderClosed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-closed", "regular");
pub const FolderCode: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-code", "regular");
pub const FolderCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-cog", "regular");
pub const FolderDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-dot", "regular");
pub const FolderDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-down", "regular");
pub const FolderGit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-git", "regular");
pub const FolderGit2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-git-2", "regular");
pub const FolderHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-heart", "regular");
pub const FolderInput: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-input", "regular");
pub const FolderKanban: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-kanban", "regular");
pub const FolderKey: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-key", "regular");
pub const FolderLock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-lock", "regular");
pub const FolderMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-minus", "regular");
pub const FolderNetwork: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-network", "regular");
pub const FolderOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-open", "regular");
pub const FolderOpenDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-open-dot", "regular");
pub const FolderOutput: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-output", "regular");
pub const FolderPen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-pen", "regular");
pub const FolderPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-plus", "regular");
pub const FolderPlusCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-plus-corner", "regular");
pub const FolderRoot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-root", "regular");
pub const FolderSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-search", "regular");
pub const FolderSearch2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-search-2", "regular");
pub const FolderSymlink: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-symlink", "regular");
pub const FolderSync: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-sync", "regular");
pub const FolderTree: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-tree", "regular");
pub const FolderUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-up", "regular");
pub const FolderUser: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-user", "regular");
pub const FolderUsers: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-users", "regular");
pub const FolderX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folder-x", "regular");
pub const Folders: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "folders", "regular");
pub const Football: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "football", "regular");
pub const FootballHelmet: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "football-helmet", "regular");
pub const Footprints: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "footprints", "regular");
pub const Forklift: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "forklift", "regular");
pub const Form: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "form", "regular");
pub const Forward: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "forward", "regular");
pub const Frame: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "frame", "regular");
pub const Fuel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "fuel", "regular");
pub const Fullscreen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "fullscreen", "regular");
pub const Funnel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "funnel", "regular");
pub const FunnelPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "funnel-plus", "regular");
pub const FunnelX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "funnel-x", "regular");
pub const Galaxy: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "galaxy", "regular");
pub const GalleryHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gallery-horizontal", "regular");
pub const GalleryHorizontalEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gallery-horizontal-end", "regular");
pub const GalleryThumbnails: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gallery-thumbnails", "regular");
pub const GalleryVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gallery-vertical", "regular");
pub const GalleryVerticalEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gallery-vertical-end", "regular");
pub const Gamepad: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gamepad", "regular");
pub const Gamepad2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gamepad-2", "regular");
pub const GamepadDirectional: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gamepad-directional", "regular");
pub const GapHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gap-horizontal", "regular");
pub const GapVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gap-vertical", "regular");
pub const Gauge: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gauge", "regular");
pub const Gavel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gavel", "regular");
pub const Gem: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gem", "regular");
pub const GeorgianLari: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "georgian-lari", "regular");
pub const Germ: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "germ", "regular");
pub const GermOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "germ-off", "regular");
pub const Ghost: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ghost", "regular");
pub const Gift: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gift", "regular");
pub const GitBranch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-branch", "regular");
pub const GitBranchMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-branch-minus", "regular");
pub const GitBranchPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-branch-plus", "regular");
pub const GitCommitHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-commit-horizontal", "regular");
pub const GitCommitVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-commit-vertical", "regular");
pub const GitCompare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-compare", "regular");
pub const GitCompareArrows: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-compare-arrows", "regular");
pub const GitFork: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-fork", "regular");
pub const GitGraph: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-graph", "regular");
pub const GitMerge: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-merge", "regular");
pub const GitMergeConflict: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-merge-conflict", "regular");
pub const GitPullRequest: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-pull-request", "regular");
pub const GitPullRequestArrow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-pull-request-arrow", "regular");
pub const GitPullRequestClosed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-pull-request-closed", "regular");
pub const GitPullRequestCreate: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-pull-request-create", "regular");
pub const GitPullRequestCreateArrow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-pull-request-create-arrow", "regular");
pub const GitPullRequestDraft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "git-pull-request-draft", "regular");
pub const GlassWater: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "glass-water", "regular");
pub const Glasses: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "glasses", "regular");
pub const Globe: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "globe", "regular");
pub const GlobeBan: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "globe-ban", "regular");
pub const GlobeCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "globe-check", "regular");
pub const GlobeClock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "globe-clock", "regular");
pub const GlobeCode: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "globe-code", "regular");
pub const GlobeLock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "globe-lock", "regular");
pub const GlobeOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "globe-off", "regular");
pub const GlobePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "globe-plus", "regular");
pub const GlobeX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "globe-x", "regular");
pub const Goal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "goal", "regular");
pub const GolfBall: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "golf-ball", "regular");
pub const Gpu: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "gpu", "regular");
pub const GraduationCap: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "graduation-cap", "regular");
pub const Grape: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grape", "regular");
pub const GraphHub: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "graph-hub", "regular");
pub const GraphPath: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "graph-path", "regular");
pub const GraphRing: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "graph-ring", "regular");
pub const GraphStar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "graph-star", "regular");
pub const Grid2x2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grid-2x2", "regular");
pub const Grid2x2Check: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grid-2x2-check", "regular");
pub const Grid2x2Plus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grid-2x2-plus", "regular");
pub const Grid2x2X: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grid-2x2-x", "regular");
pub const Grid3x2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grid-3x2", "regular");
pub const Grid3x3: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grid-3x3", "regular");
pub const Grid3x3Off: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grid-3x3-off", "regular");
pub const GridLines: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grid-lines", "regular");
pub const GridLinesHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grid-lines-horizontal", "regular");
pub const GridLinesVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grid-lines-vertical", "regular");
pub const Grip: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grip", "regular");
pub const GripHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grip-horizontal", "regular");
pub const GripVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "grip-vertical", "regular");
pub const Groceries: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "groceries", "regular");
pub const Group: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "group", "regular");
pub const Guitar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "guitar", "regular");
pub const GuitarElectric: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "guitar-electric", "regular");
pub const HalfNote: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "half-note", "regular");
pub const Ham: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ham", "regular");
pub const Hamburger: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hamburger", "regular");
pub const Hammer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hammer", "regular");
pub const Hand: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hand", "regular");
pub const HandCoins: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hand-coins", "regular");
pub const HandFist: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hand-fist", "regular");
pub const HandGrab: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hand-grab", "regular");
pub const HandHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hand-heart", "regular");
pub const HandHelping: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hand-helping", "regular");
pub const HandMetal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hand-metal", "regular");
pub const HandPlatter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hand-platter", "regular");
pub const HandTruck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hand-truck", "regular");
pub const Handbag: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "handbag", "regular");
pub const HandleBottomRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "handle-bottom-right", "regular");
pub const HandsFolded: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hands-folded", "regular");
pub const Handshake: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "handshake", "regular");
pub const HardDrive: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hard-drive", "regular");
pub const HardDriveDownload: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hard-drive-download", "regular");
pub const HardDriveUpload: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hard-drive-upload", "regular");
pub const HardHat: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hard-hat", "regular");
pub const Hash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hash", "regular");
pub const HatGlasses: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hat-glasses", "regular");
pub const Haze: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "haze", "regular");
pub const Hd: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hd", "regular");
pub const HdmiPort: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hdmi-port", "regular");
pub const Heading1: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heading-1", "regular");
pub const Heading2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heading-2", "regular");
pub const Heading3: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heading-3", "regular");
pub const Heading4: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heading-4", "regular");
pub const Heading5: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heading-5", "regular");
pub const Heading6: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heading-6", "regular");
pub const HeadphoneOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "headphone-off", "regular");
pub const Headphones: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "headphones", "regular");
pub const Headset: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "headset", "regular");
pub const Heart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heart", "regular");
pub const HeartCrack: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heart-crack", "regular");
pub const HeartHandshake: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heart-handshake", "regular");
pub const HeartMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heart-minus", "regular");
pub const HeartOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heart-off", "regular");
pub const HeartPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heart-plus", "regular");
pub const HeartPulse: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heart-pulse", "regular");
pub const HeartX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heart-x", "regular");
pub const Heater: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "heater", "regular");
pub const Helicopter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "helicopter", "regular");
pub const Hexagon: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hexagon", "regular");
pub const Highlighter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "highlighter", "regular");
pub const HikingStick: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hiking-stick", "regular");
pub const HockeyStick: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hockey-stick", "regular");
pub const Hole: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hole", "regular");
pub const Hop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hop", "regular");
pub const HopOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hop-off", "regular");
pub const Hospital: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hospital", "regular");
pub const HotAirBalloon: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hot-air-balloon", "regular");
pub const Hotel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hotel", "regular");
pub const Hourglass: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hourglass", "regular");
pub const HourglassCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "hourglass-cog", "regular");
pub const House: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "house", "regular");
pub const HouseArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "house-arrow-left", "regular");
pub const HouseArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "house-arrow-right", "regular");
pub const HouseCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "house-cog", "regular");
pub const HouseHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "house-heart", "regular");
pub const HousePlug: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "house-plug", "regular");
pub const HousePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "house-plus", "regular");
pub const HousePlusCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "house-plus-center", "regular");
pub const HouseWifi: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "house-wifi", "regular");
pub const Houses: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "houses", "regular");
pub const IceCreamBowl: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ice-cream-bowl", "regular");
pub const IceCreamCone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ice-cream-cone", "regular");
pub const IceSkate: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ice-skate", "regular");
pub const IdCard: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "id-card", "regular");
pub const IdCardLanyard: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "id-card-lanyard", "regular");
pub const Image: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "image", "regular");
pub const ImageDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "image-down", "regular");
pub const ImageExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "image-exclamation-point", "regular");
pub const ImageMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "image-minus", "regular");
pub const ImageOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "image-off", "regular");
pub const ImagePlay: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "image-play", "regular");
pub const ImagePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "image-plus", "regular");
pub const ImageSparkles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "image-sparkles", "regular");
pub const ImageUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "image-up", "regular");
pub const ImageUpscale: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "image-upscale", "regular");
pub const Images: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "images", "regular");
pub const Import: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "import", "regular");
pub const Inbox: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "inbox", "regular");
pub const IndianRupee: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "indian-rupee", "regular");
pub const Infinity: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "infinity", "regular");
pub const Info: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "info", "regular");
pub const InspectionPanel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "inspection-panel", "regular");
pub const Italic: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "italic", "regular");
pub const IterationCcw: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "iteration-ccw", "regular");
pub const IterationCw: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "iteration-cw", "regular");
pub const IvBag: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "iv-bag", "regular");
pub const Jacket: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "jacket", "regular");
pub const JapaneseYen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "japanese-yen", "regular");
pub const Joystick: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "joystick", "regular");
pub const Kanban: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "kanban", "regular");
pub const Kayak: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "kayak", "regular");
pub const KazakhTenge: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "kazakh-tenge", "regular");
pub const Key: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "key", "regular");
pub const KeyRound: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "key-round", "regular");
pub const KeySquare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "key-square", "regular");
pub const Keyboard: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "keyboard", "regular");
pub const KeyboardMusic: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "keyboard-music", "regular");
pub const KeyboardOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "keyboard-off", "regular");
pub const Lambda: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lambda", "regular");
pub const Lamp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lamp", "regular");
pub const LampCeiling: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lamp-ceiling", "regular");
pub const LampDesk: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lamp-desk", "regular");
pub const LampFloor: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lamp-floor", "regular");
pub const LampWallDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lamp-wall-down", "regular");
pub const LampWallUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lamp-wall-up", "regular");
pub const LandPlot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "land-plot", "regular");
pub const Landmark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "landmark", "regular");
pub const Languages: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "languages", "regular");
pub const Laptop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "laptop", "regular");
pub const LaptopMinimal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "laptop-minimal", "regular");
pub const LaptopMinimalCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "laptop-minimal-check", "regular");
pub const Laser: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "laser", "regular");
pub const Lasso: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lasso", "regular");
pub const LassoSelect: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lasso-select", "regular");
pub const LayerArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layer-arrow-down", "regular");
pub const LayerArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layer-arrow-up", "regular");
pub const Layers: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layers", "regular");
pub const Layers2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layers-2", "regular");
pub const LayersArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layers-arrow-down", "regular");
pub const LayersArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layers-arrow-up", "regular");
pub const LayersMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layers-minus", "regular");
pub const LayersPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layers-plus", "regular");
pub const LayoutArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layout-arrow-down", "regular");
pub const LayoutArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layout-arrow-right", "regular");
pub const LayoutDashboard: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layout-dashboard", "regular");
pub const LayoutFreeform: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layout-freeform", "regular");
pub const LayoutGrid: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layout-grid", "regular");
pub const LayoutGridCircles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layout-grid-circles", "regular");
pub const LayoutGridPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layout-grid-plus", "regular");
pub const LayoutList: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layout-list", "regular");
pub const LayoutPanelLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layout-panel-left", "regular");
pub const LayoutPanelTop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layout-panel-top", "regular");
pub const LayoutTemplate: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "layout-template", "regular");
pub const Leaf: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "leaf", "regular");
pub const LeafyGreen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "leafy-green", "regular");
pub const Lectern: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lectern", "regular");
pub const Lens: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lens", "regular");
pub const LensConcave: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lens-concave", "regular");
pub const LensConvex: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lens-convex", "regular");
pub const LetterA: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-a", "regular");
pub const LetterB: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-b", "regular");
pub const LetterC: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-c", "regular");
pub const LetterD: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-d", "regular");
pub const LetterE: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-e", "regular");
pub const LetterF: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-f", "regular");
pub const LetterG: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-g", "regular");
pub const LetterH: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-h", "regular");
pub const LetterI: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-i", "regular");
pub const LetterJ: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-j", "regular");
pub const LetterK: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-k", "regular");
pub const LetterL: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-l", "regular");
pub const LetterM: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-m", "regular");
pub const LetterN: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-n", "regular");
pub const LetterO: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-o", "regular");
pub const LetterP: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-p", "regular");
pub const LetterQ: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-q", "regular");
pub const LetterR: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-r", "regular");
pub const LetterS: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-s", "regular");
pub const LetterSpacing: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-spacing", "regular");
pub const LetterT: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-t", "regular");
pub const LetterU: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-u", "regular");
pub const LetterV: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-v", "regular");
pub const LetterW: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-w", "regular");
pub const LetterX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-x", "regular");
pub const LetterY: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-y", "regular");
pub const LetterZ: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letter-z", "regular");
pub const Letters: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "letters", "regular");
pub const Library: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "library", "regular");
pub const LibraryBig: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "library-big", "regular");
pub const LifeBuoy: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "life-buoy", "regular");
pub const Ligature: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ligature", "regular");
pub const Lightbulb: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lightbulb", "regular");
pub const LightbulbOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lightbulb-off", "regular");
pub const Lighthouse: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lighthouse", "regular");
pub const LineDotBottomVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "line-dot-bottom-vertical", "regular");
pub const LineDotLeftHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "line-dot-left-horizontal", "regular");
pub const LineDotRightHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "line-dot-right-horizontal", "regular");
pub const LineDotTopVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "line-dot-top-vertical", "regular");
pub const LineHeight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "line-height", "regular");
pub const LineSquiggle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "line-squiggle", "regular");
pub const LineStyle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "line-style", "regular");
pub const Link: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "link", "regular");
pub const LinkBroken: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "link-broken", "regular");
pub const LinkHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "link-horizontal", "regular");
pub const LinkHorizontalBroken: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "link-horizontal-broken", "regular");
pub const LinkHorizontalOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "link-horizontal-off", "regular");
pub const LinkInterlocked: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "link-interlocked", "regular");
pub const LinkOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "link-off", "regular");
pub const List: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list", "regular");
pub const ListCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-check", "regular");
pub const ListChecks: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-checks", "regular");
pub const ListChevronsDownUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-chevrons-down-up", "regular");
pub const ListChevronsUpDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-chevrons-up-down", "regular");
pub const ListClock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-clock", "regular");
pub const ListCollapse: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-collapse", "regular");
pub const ListEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-end", "regular");
pub const ListFilter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-filter", "regular");
pub const ListFilterPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-filter-plus", "regular");
pub const ListIndentDecrease: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-indent-decrease", "regular");
pub const ListIndentIncrease: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-indent-increase", "regular");
pub const ListMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-minus", "regular");
pub const ListMusic: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-music", "regular");
pub const ListOrdered: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-ordered", "regular");
pub const ListPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-plus", "regular");
pub const ListRestart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-restart", "regular");
pub const ListSortAscending: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-sort-ascending", "regular");
pub const ListSortDescending: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-sort-descending", "regular");
pub const ListStart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-start", "regular");
pub const ListTodo: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-todo", "regular");
pub const ListTree: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-tree", "regular");
pub const ListVideo: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-video", "regular");
pub const ListX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-x", "regular");
pub const ListXCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "list-x-corner", "regular");
pub const Loader: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "loader", "regular");
pub const LoaderCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "loader-circle", "regular");
pub const LoaderPinwheel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "loader-pinwheel", "regular");
pub const Locate: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "locate", "regular");
pub const LocateFixed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "locate-fixed", "regular");
pub const LocateOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "locate-off", "regular");
pub const Lock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lock", "regular");
pub const LockKeyhole: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lock-keyhole", "regular");
pub const LockKeyholeOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lock-keyhole-open", "regular");
pub const LockOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lock-open", "regular");
pub const LogIn: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "log-in", "regular");
pub const LogOut: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "log-out", "regular");
pub const Logs: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "logs", "regular");
pub const Lollipop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "lollipop", "regular");
pub const Luggage: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "luggage", "regular");
pub const Magnet: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "magnet", "regular");
pub const Mail: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail", "regular");
pub const MailBadge: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-badge", "regular");
pub const MailCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-check", "regular");
pub const MailClock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-clock", "regular");
pub const MailDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-dot", "regular");
pub const MailExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-exclamation-point", "regular");
pub const MailMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-minus", "regular");
pub const MailOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-open", "regular");
pub const MailPen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-pen", "regular");
pub const MailPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-plus", "regular");
pub const MailQuestionMark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-question-mark", "regular");
pub const MailSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-search", "regular");
pub const MailSend: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-send", "regular");
pub const MailX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mail-x", "regular");
pub const Mailbox: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mailbox", "regular");
pub const Mails: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mails", "regular");
pub const Mango: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mango", "regular");
pub const Map: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map", "regular");
pub const MapMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-minus", "regular");
pub const MapPin: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin", "regular");
pub const MapPinCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin-check", "regular");
pub const MapPinCheckInside: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin-check-inside", "regular");
pub const MapPinHouse: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin-house", "regular");
pub const MapPinMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin-minus", "regular");
pub const MapPinMinusInside: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin-minus-inside", "regular");
pub const MapPinOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin-off", "regular");
pub const MapPinPen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin-pen", "regular");
pub const MapPinPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin-plus", "regular");
pub const MapPinPlusInside: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin-plus-inside", "regular");
pub const MapPinSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin-search", "regular");
pub const MapPinX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin-x", "regular");
pub const MapPinXInside: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pin-x-inside", "regular");
pub const MapPinned: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-pinned", "regular");
pub const MapPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "map-plus", "regular");
pub const Margin: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "margin", "regular");
pub const MarginBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "margin-bottom", "regular");
pub const MarginHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "margin-horizontal", "regular");
pub const MarginLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "margin-left", "regular");
pub const MarginRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "margin-right", "regular");
pub const MarginTop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "margin-top", "regular");
pub const MarginVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "margin-vertical", "regular");
pub const Mars: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mars", "regular");
pub const MarsStroke: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mars-stroke", "regular");
pub const Martini: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "martini", "regular");
pub const Maximize: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "maximize", "regular");
pub const Maximize2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "maximize-2", "regular");
pub const Medal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "medal", "regular");
pub const Megaphone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "megaphone", "regular");
pub const MegaphoneOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "megaphone-off", "regular");
pub const MemoryStick: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "memory-stick", "regular");
pub const Menu: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "menu", "regular");
pub const Merge: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "merge", "regular");
pub const MessageCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle", "regular");
pub const MessageCircleCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-check", "regular");
pub const MessageCircleCode: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-code", "regular");
pub const MessageCircleDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-dashed", "regular");
pub const MessageCircleDashedCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-dashed-check", "regular");
pub const MessageCircleExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-exclamation-point", "regular");
pub const MessageCircleHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-heart", "regular");
pub const MessageCircleMore: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-more", "regular");
pub const MessageCircleOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-off", "regular");
pub const MessageCirclePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-plus", "regular");
pub const MessageCircleQuestionMark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-question-mark", "regular");
pub const MessageCircleReply: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-reply", "regular");
pub const MessageCircleText: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-text", "regular");
pub const MessageCircleX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-circle-x", "regular");
pub const MessageSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square", "regular");
pub const MessageSquareCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-check", "regular");
pub const MessageSquareCode: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-code", "regular");
pub const MessageSquareDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-dashed", "regular");
pub const MessageSquareDiff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-diff", "regular");
pub const MessageSquareDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-dot", "regular");
pub const MessageSquareExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-exclamation-point", "regular");
pub const MessageSquareHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-heart", "regular");
pub const MessageSquareLock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-lock", "regular");
pub const MessageSquareMore: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-more", "regular");
pub const MessageSquareOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-off", "regular");
pub const MessageSquarePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-plus", "regular");
pub const MessageSquareQuote: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-quote", "regular");
pub const MessageSquareReply: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-reply", "regular");
pub const MessageSquareShare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-share", "regular");
pub const MessageSquareText: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-text", "regular");
pub const MessageSquareX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "message-square-x", "regular");
pub const MessagesCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "messages-circle", "regular");
pub const MessagesSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "messages-square", "regular");
pub const Metronome: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "metronome", "regular");
pub const Mic: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mic", "regular");
pub const MicAudioLines: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mic-audio-lines", "regular");
pub const MicOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mic-off", "regular");
pub const MicSignal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mic-signal", "regular");
pub const MicVocal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mic-vocal", "regular");
pub const Microchip: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "microchip", "regular");
pub const Microscope: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "microscope", "regular");
pub const Microwave: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "microwave", "regular");
pub const MidiPort: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "midi-port", "regular");
pub const Milestone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "milestone", "regular");
pub const Milk: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "milk", "regular");
pub const MilkOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "milk-off", "regular");
pub const Minimize: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "minimize", "regular");
pub const Minimize2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "minimize-2", "regular");
pub const Minus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "minus", "regular");
pub const MirrorRectangular: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mirror-rectangular", "regular");
pub const MirrorRound: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mirror-round", "regular");
pub const Monitor: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor", "regular");
pub const MonitorActivity: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-activity", "regular");
pub const MonitorCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-check", "regular");
pub const MonitorCloud: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-cloud", "regular");
pub const MonitorCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-cog", "regular");
pub const MonitorDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-dot", "regular");
pub const MonitorDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-down", "regular");
pub const MonitorOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-off", "regular");
pub const MonitorPause: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-pause", "regular");
pub const MonitorPc: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-pc", "regular");
pub const MonitorPlay: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-play", "regular");
pub const MonitorSmartphone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-smartphone", "regular");
pub const MonitorSpeaker: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-speaker", "regular");
pub const MonitorStop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-stop", "regular");
pub const MonitorUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-up", "regular");
pub const MonitorX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "monitor-x", "regular");
pub const Moon: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "moon", "regular");
pub const MoonStar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "moon-star", "regular");
pub const Mop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mop", "regular");
pub const MopSparkles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mop-sparkles", "regular");
pub const Moped: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "moped", "regular");
pub const Mosque: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mosque", "regular");
pub const Motorbike: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "motorbike", "regular");
pub const MoundShovel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mound-shovel", "regular");
pub const Mountain: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mountain", "regular");
pub const MountainSnow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mountain-snow", "regular");
pub const Mouse: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mouse", "regular");
pub const MouseLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mouse-left", "regular");
pub const MouseOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mouse-off", "regular");
pub const MousePointer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mouse-pointer", "regular");
pub const MousePointer2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mouse-pointer-2", "regular");
pub const MousePointer2Off: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mouse-pointer-2-off", "regular");
pub const MousePointerBan: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mouse-pointer-ban", "regular");
pub const MousePointerClick: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mouse-pointer-click", "regular");
pub const MouseRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mouse-right", "regular");
pub const Mouth: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mouth", "regular");
pub const MouthOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "mouth-off", "regular");
pub const Move: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move", "regular");
pub const Move3d: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-3d", "regular");
pub const MoveDiagonal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-diagonal", "regular");
pub const MoveDiagonal2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-diagonal-2", "regular");
pub const MoveDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-down", "regular");
pub const MoveDownLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-down-left", "regular");
pub const MoveDownRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-down-right", "regular");
pub const MoveHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-horizontal", "regular");
pub const MoveLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-left", "regular");
pub const MoveRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-right", "regular");
pub const MoveUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-up", "regular");
pub const MoveUpLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-up-left", "regular");
pub const MoveUpRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-up-right", "regular");
pub const MoveVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "move-vertical", "regular");
pub const Navigation: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "navigation", "regular");
pub const NavigationOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "navigation-off", "regular");
pub const NavigationVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "navigation-vertical", "regular");
pub const NavigationVerticalOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "navigation-vertical-off", "regular");
pub const NepaliRupee: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "nepali-rupee", "regular");
pub const Network: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "network", "regular");
pub const Newspaper: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "newspaper", "regular");
pub const Nfc: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "nfc", "regular");
pub const NigerianNaira: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "nigerian-naira", "regular");
pub const NonBinary: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "non-binary", "regular");
pub const Notebook: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "notebook", "regular");
pub const NotebookDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "notebook-dot", "regular");
pub const NotebookPen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "notebook-pen", "regular");
pub const NotebookTabs: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "notebook-tabs", "regular");
pub const NotebookText: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "notebook-text", "regular");
pub const NotepadText: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "notepad-text", "regular");
pub const NotepadTextDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "notepad-text-dashed", "regular");
pub const Numbers: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "numbers", "regular");
pub const Nut: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "nut", "regular");
pub const NutOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "nut-off", "regular");
pub const Octagon: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "octagon", "regular");
pub const OctagonExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "octagon-exclamation-point", "regular");
pub const OctagonMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "octagon-minus", "regular");
pub const OctagonPause: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "octagon-pause", "regular");
pub const OctagonX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "octagon-x", "regular");
pub const Omega: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "omega", "regular");
pub const Opacity: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "opacity", "regular");
pub const Option: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "option", "regular");
pub const Orbit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "orbit", "regular");
pub const Origami: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "origami", "regular");
pub const Package: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "package", "regular");
pub const Package2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "package-2", "regular");
pub const PackageArrowBendUpLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "package-arrow-bend-up-left", "regular");
pub const PackageCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "package-check", "regular");
pub const PackageMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "package-minus", "regular");
pub const PackageOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "package-open", "regular");
pub const PackagePen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "package-pen", "regular");
pub const PackagePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "package-plus", "regular");
pub const PackageQuestionMark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "package-question-mark", "regular");
pub const PackageSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "package-search", "regular");
pub const PackageX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "package-x", "regular");
pub const PaintBucket: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "paint-bucket", "regular");
pub const PaintGun: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "paint-gun", "regular");
pub const PaintRoller: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "paint-roller", "regular");
pub const Paintbrush: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "paintbrush", "regular");
pub const PaintbrushVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "paintbrush-vertical", "regular");
pub const Palette: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "palette", "regular");
pub const Panda: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panda", "regular");
pub const PanelBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-bottom", "regular");
pub const PanelBottomClose: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-bottom-close", "regular");
pub const PanelBottomDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-bottom-dashed", "regular");
pub const PanelBottomOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-bottom-open", "regular");
pub const PanelLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-left", "regular");
pub const PanelLeftClose: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-left-close", "regular");
pub const PanelLeftDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-left-dashed", "regular");
pub const PanelLeftOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-left-open", "regular");
pub const PanelLeftRightDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-left-right-dashed", "regular");
pub const PanelRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-right", "regular");
pub const PanelRightClose: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-right-close", "regular");
pub const PanelRightDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-right-dashed", "regular");
pub const PanelRightOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-right-open", "regular");
pub const PanelTop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-top", "regular");
pub const PanelTopBottomDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-top-bottom-dashed", "regular");
pub const PanelTopClose: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-top-close", "regular");
pub const PanelTopDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-top-dashed", "regular");
pub const PanelTopOpen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panel-top-open", "regular");
pub const PanelsLeftBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panels-left-bottom", "regular");
pub const PanelsRightBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panels-right-bottom", "regular");
pub const PanelsTopLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "panels-top-left", "regular");
pub const PaperBag: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "paper-bag", "regular");
pub const Paperclip: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "paperclip", "regular");
pub const Parasol: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "parasol", "regular");
pub const Parentheses: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "parentheses", "regular");
pub const Park: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "park", "regular");
pub const ParkingMeter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "parking-meter", "regular");
pub const PartyPopper: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "party-popper", "regular");
pub const Pause: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pause", "regular");
pub const PawPrint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "paw-print", "regular");
pub const PcCase: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pc-case", "regular");
pub const Pen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pen", "regular");
pub const PenLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pen-line", "regular");
pub const PenOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pen-off", "regular");
pub const PenTool: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pen-tool", "regular");
pub const Pencil: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pencil", "regular");
pub const PencilLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pencil-line", "regular");
pub const PencilOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pencil-off", "regular");
pub const PencilRuler: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pencil-ruler", "regular");
pub const PencilSparkles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pencil-sparkles", "regular");
pub const Pentagon: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pentagon", "regular");
pub const Percent: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "percent", "regular");
pub const PerfumeBottle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "perfume-bottle", "regular");
pub const Person: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person", "regular");
pub const PersonArmsSpread: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person-arms-spread", "regular");
pub const PersonCycling: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person-cycling", "regular");
pub const PersonEllipse: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person-ellipse", "regular");
pub const PersonHeight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person-height", "regular");
pub const PersonRunning: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person-running", "regular");
pub const PersonSitting: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person-sitting", "regular");
pub const PersonSwimming: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person-swimming", "regular");
pub const PersonWalking: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person-walking", "regular");
pub const PersonWalkingCane: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person-walking-cane", "regular");
pub const PersonWalkingStick: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person-walking-stick", "regular");
pub const PersonWheelchair: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person-wheelchair", "regular");
pub const PersonWheelchairMobility: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "person-wheelchair-mobility", "regular");
pub const PersonsHoldingHands: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "persons-holding-hands", "regular");
pub const Phi: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "phi", "regular");
pub const PhilippinePeso: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "philippine-peso", "regular");
pub const Phone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "phone", "regular");
pub const PhoneCall: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "phone-call", "regular");
pub const PhoneForwarded: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "phone-forwarded", "regular");
pub const PhoneIncoming: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "phone-incoming", "regular");
pub const PhoneLog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "phone-log", "regular");
pub const PhoneMissed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "phone-missed", "regular");
pub const PhoneOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "phone-off", "regular");
pub const PhoneOutgoing: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "phone-outgoing", "regular");
pub const Pi: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pi", "regular");
pub const Piano: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "piano", "regular");
pub const Pickaxe: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pickaxe", "regular");
pub const PictureInPicture: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "picture-in-picture", "regular");
pub const PictureInPicture2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "picture-in-picture-2", "regular");
pub const PiggyBank: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "piggy-bank", "regular");
pub const Pilcrow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pilcrow", "regular");
pub const PilcrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pilcrow-left", "regular");
pub const PilcrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pilcrow-right", "regular");
pub const Pill: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pill", "regular");
pub const PillBottle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pill-bottle", "regular");
pub const Pin: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pin", "regular");
pub const PinOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pin-off", "regular");
pub const Pipette: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pipette", "regular");
pub const Pizza: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pizza", "regular");
pub const Plane: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "plane", "regular");
pub const PlaneLanding: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "plane-landing", "regular");
pub const PlaneOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "plane-off", "regular");
pub const PlaneTakeoff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "plane-takeoff", "regular");
pub const PlantPot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "plant-pot", "regular");
pub const Play: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "play", "regular");
pub const PlayOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "play-off", "regular");
pub const PlayingCard: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "playing-card", "regular");
pub const PlayingCards: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "playing-cards", "regular");
pub const PlayingCardsFan: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "playing-cards-fan", "regular");
pub const Plug: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "plug", "regular");
pub const Plug2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "plug-2", "regular");
pub const PlugZap: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "plug-zap", "regular");
pub const Plus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "plus", "regular");
pub const PocketKnife: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pocket-knife", "regular");
pub const Podium: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "podium", "regular");
pub const Pointer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pointer", "regular");
pub const PointerOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pointer-off", "regular");
pub const Popcorn: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "popcorn", "regular");
pub const Popsicle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "popsicle", "regular");
pub const PoundSterling: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pound-sterling", "regular");
pub const Power: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "power", "regular");
pub const PowerOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "power-off", "regular");
pub const Presentation: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "presentation", "regular");
pub const Printer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "printer", "regular");
pub const Printer3d: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "printer-3d", "regular");
pub const PrinterCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "printer-check", "regular");
pub const PrinterX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "printer-x", "regular");
pub const Projector: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "projector", "regular");
pub const Proportions: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "proportions", "regular");
pub const Puzzle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "puzzle", "regular");
pub const Pyramid: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "pyramid", "regular");
pub const QrCode: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "qr-code", "regular");
pub const QuestionMark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "question-mark", "regular");
pub const Quote: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "quote", "regular");
pub const Rabbit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rabbit", "regular");
pub const Radar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "radar", "regular");
pub const Radiation: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "radiation", "regular");
pub const Radical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "radical", "regular");
pub const Radio: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "radio", "regular");
pub const RadioOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "radio-off", "regular");
pub const RadioReceiver: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "radio-receiver", "regular");
pub const RadioTower: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "radio-tower", "regular");
pub const Radius: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "radius", "regular");
pub const Rainbow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rainbow", "regular");
pub const Rat: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rat", "regular");
pub const Ratio: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ratio", "regular");
pub const Receipt: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "receipt", "regular");
pub const ReceiptCent: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "receipt-cent", "regular");
pub const ReceiptEuro: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "receipt-euro", "regular");
pub const ReceiptIndianRupee: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "receipt-indian-rupee", "regular");
pub const ReceiptJapaneseYen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "receipt-japanese-yen", "regular");
pub const ReceiptPoundSterling: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "receipt-pound-sterling", "regular");
pub const ReceiptRussianRuble: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "receipt-russian-ruble", "regular");
pub const ReceiptSwissFranc: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "receipt-swiss-franc", "regular");
pub const ReceiptText: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "receipt-text", "regular");
pub const ReceiptTurkishLira: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "receipt-turkish-lira", "regular");
pub const RectangleCircle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rectangle-circle", "regular");
pub const RectangleEllipsis: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rectangle-ellipsis", "regular");
pub const RectangleGoggles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rectangle-goggles", "regular");
pub const RectangleHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rectangle-horizontal", "regular");
pub const RectangleHorizontalPlay: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rectangle-horizontal-play", "regular");
pub const RectangleHorizontalPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rectangle-horizontal-plus", "regular");
pub const RectangleVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rectangle-vertical", "regular");
pub const RectangleVerticalArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rectangle-vertical-arrow-down", "regular");
pub const Recycle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "recycle", "regular");
pub const Redo: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "redo", "regular");
pub const Redo2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "redo-2", "regular");
pub const RedoDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "redo-dot", "regular");
pub const RefreshCcw: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "refresh-ccw", "regular");
pub const RefreshCcwDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "refresh-ccw-dot", "regular");
pub const RefreshCw: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "refresh-cw", "regular");
pub const RefreshCwOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "refresh-cw-off", "regular");
pub const Refrigerator: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "refrigerator", "regular");
pub const Regex: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "regex", "regular");
pub const RemoveFormatting: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "remove-formatting", "regular");
pub const Repeat: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "repeat", "regular");
pub const Repeat1: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "repeat-1", "regular");
pub const Repeat2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "repeat-2", "regular");
pub const RepeatOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "repeat-off", "regular");
pub const Replace: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "replace", "regular");
pub const ReplaceAll: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "replace-all", "regular");
pub const Reply: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "reply", "regular");
pub const ReplyAll: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "reply-all", "regular");
pub const Rewind: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rewind", "regular");
pub const Ribbon: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ribbon", "regular");
pub const Road: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "road", "regular");
pub const RobotArm: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "robot-arm", "regular");
pub const RobotVacuum: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "robot-vacuum", "regular");
pub const Rocket: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rocket", "regular");
pub const RockingChair: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rocking-chair", "regular");
pub const RollerCoaster: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "roller-coaster", "regular");
pub const Rose: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rose", "regular");
pub const Rotate3d: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rotate-3d", "regular");
pub const RotateCcw: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rotate-ccw", "regular");
pub const RotateCcwClock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rotate-ccw-clock", "regular");
pub const RotateCcwKey: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rotate-ccw-key", "regular");
pub const RotateCcwSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rotate-ccw-square", "regular");
pub const RotateCw: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rotate-cw", "regular");
pub const RotateCwClock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rotate-cw-clock", "regular");
pub const RotateCwFadingClock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rotate-cw-fading-clock", "regular");
pub const RotateCwSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rotate-cw-square", "regular");
pub const Route: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "route", "regular");
pub const RouteArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "route-arrow-right", "regular");
pub const RouteOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "route-off", "regular");
pub const Router: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "router", "regular");
pub const Rows2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rows-2", "regular");
pub const Rows2PlusBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rows-2-plus-bottom", "regular");
pub const Rows2PlusTop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rows-2-plus-top", "regular");
pub const Rows3: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rows-3", "regular");
pub const Rows4: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rows-4", "regular");
pub const Rss: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rss", "regular");
pub const RugbyBall: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "rugby-ball", "regular");
pub const Ruler: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ruler", "regular");
pub const RulerDimensionLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ruler-dimension-line", "regular");
pub const RussianRuble: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "russian-ruble", "regular");
pub const Sailboat: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sailboat", "regular");
pub const Salad: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "salad", "regular");
pub const Sandwich: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sandwich", "regular");
pub const Satellite: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "satellite", "regular");
pub const SatelliteDish: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "satellite-dish", "regular");
pub const SaudiRiyal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "saudi-riyal", "regular");
pub const Save: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "save", "regular");
pub const SaveAll: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "save-all", "regular");
pub const SaveCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "save-check", "regular");
pub const SaveOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "save-off", "regular");
pub const SavePen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "save-pen", "regular");
pub const SavePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "save-plus", "regular");
pub const Scale: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scale", "regular");
pub const Scale3d: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scale-3d", "regular");
pub const Scaling: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scaling", "regular");
pub const Scan: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scan", "regular");
pub const ScanBarcode: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scan-barcode", "regular");
pub const ScanBox: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scan-box", "regular");
pub const ScanEye: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scan-eye", "regular");
pub const ScanFace: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scan-face", "regular");
pub const ScanHeart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scan-heart", "regular");
pub const ScanLine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scan-line", "regular");
pub const ScanQrCode: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scan-qr-code", "regular");
pub const ScanSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scan-search", "regular");
pub const ScanSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scan-square", "regular");
pub const ScanText: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scan-text", "regular");
pub const School: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "school", "regular");
pub const Scissors: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scissors", "regular");
pub const ScissorsLineDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scissors-line-dashed", "regular");
pub const Scooter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scooter", "regular");
pub const ScratchBlocks: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scratch-blocks", "regular");
pub const ScreenShare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "screen-share", "regular");
pub const ScreenShareOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "screen-share-off", "regular");
pub const Screw: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "screw", "regular");
pub const Screwdriver: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "screwdriver", "regular");
pub const Scroll: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scroll", "regular");
pub const ScrollText: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "scroll-text", "regular");
pub const Search: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "search", "regular");
pub const SearchCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "search-check", "regular");
pub const SearchCode: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "search-code", "regular");
pub const SearchExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "search-exclamation-point", "regular");
pub const SearchSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "search-slash", "regular");
pub const SearchSparkles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "search-sparkles", "regular");
pub const SearchX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "search-x", "regular");
pub const Section: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "section", "regular");
pub const Send: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "send", "regular");
pub const SendHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "send-horizontal", "regular");
pub const SendToBack: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "send-to-back", "regular");
pub const SeparatorHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "separator-horizontal", "regular");
pub const SeparatorVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "separator-vertical", "regular");
pub const Server: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "server", "regular");
pub const ServerCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "server-cog", "regular");
pub const ServerCrash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "server-crash", "regular");
pub const ServerNas: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "server-nas", "regular");
pub const ServerOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "server-off", "regular");
pub const ServerPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "server-plus", "regular");
pub const Settings: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "settings", "regular");
pub const Settings2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "settings-2", "regular");
pub const Shapes: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shapes", "regular");
pub const Share: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "share", "regular");
pub const Share2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "share-2", "regular");
pub const Sheet: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sheet", "regular");
pub const Shell: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shell", "regular");
pub const ShelvingUnit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shelving-unit", "regular");
pub const Shield: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield", "regular");
pub const ShieldBan: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-ban", "regular");
pub const ShieldCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-check", "regular");
pub const ShieldCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-cog", "regular");
pub const ShieldCogCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-cog-corner", "regular");
pub const ShieldEllipsis: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-ellipsis", "regular");
pub const ShieldExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-exclamation-point", "regular");
pub const ShieldHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-half", "regular");
pub const ShieldHouse: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-house", "regular");
pub const ShieldKeyhole: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-keyhole", "regular");
pub const ShieldLock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-lock", "regular");
pub const ShieldMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-minus", "regular");
pub const ShieldOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-off", "regular");
pub const ShieldPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-plus", "regular");
pub const ShieldQuestionMark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-question-mark", "regular");
pub const ShieldUser: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-user", "regular");
pub const ShieldX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shield-x", "regular");
pub const Ship: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ship", "regular");
pub const ShipCargo: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ship-cargo", "regular");
pub const ShipWheel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ship-wheel", "regular");
pub const Shirt: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shirt", "regular");
pub const ShoppingBag: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shopping-bag", "regular");
pub const ShoppingBasket: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shopping-basket", "regular");
pub const ShoppingCart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shopping-cart", "regular");
pub const ShoppingCartMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shopping-cart-minus", "regular");
pub const ShoppingCartPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shopping-cart-plus", "regular");
pub const Shovel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shovel", "regular");
pub const ShowerHead: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shower-head", "regular");
pub const Shredder: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shredder", "regular");
pub const Shrimp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shrimp", "regular");
pub const ShrimpOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shrimp-off", "regular");
pub const Shrink: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shrink", "regular");
pub const Shrub: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shrub", "regular");
pub const Shuffle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shuffle", "regular");
pub const Shuttlecock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "shuttlecock", "regular");
pub const Sigma: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sigma", "regular");
pub const Signal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "signal", "regular");
pub const SignalHigh: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "signal-high", "regular");
pub const SignalLow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "signal-low", "regular");
pub const SignalMedium: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "signal-medium", "regular");
pub const SignalZero: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "signal-zero", "regular");
pub const Signature: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "signature", "regular");
pub const Signpost: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "signpost", "regular");
pub const SignpostBig: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "signpost-big", "regular");
pub const Siren: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "siren", "regular");
pub const SirenOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "siren-off", "regular");
pub const SixteenthNotes: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sixteenth-notes", "regular");
pub const SkipBack: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "skip-back", "regular");
pub const SkipForward: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "skip-forward", "regular");
pub const Skull: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "skull", "regular");
pub const Slash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "slash", "regular");
pub const Slice: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "slice", "regular");
pub const SlidersHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sliders-horizontal", "regular");
pub const SlidersVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sliders-vertical", "regular");
pub const Smartphone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "smartphone", "regular");
pub const SmartphoneCharging: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "smartphone-charging", "regular");
pub const SmartphoneNfc: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "smartphone-nfc", "regular");
pub const SmartphoneUserRound: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "smartphone-user-round", "regular");
pub const Snail: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "snail", "regular");
pub const Snowflake: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "snowflake", "regular");
pub const SoapDispenserDroplet: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "soap-dispenser-droplet", "regular");
pub const Sofa: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sofa", "regular");
pub const SolarPanel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "solar-panel", "regular");
pub const Soup: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "soup", "regular");
pub const Space: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "space", "regular");
pub const Spade: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "spade", "regular");
pub const Sparkle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sparkle", "regular");
pub const Sparkles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sparkles", "regular");
pub const Speaker: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "speaker", "regular");
pub const Speech: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "speech", "regular");
pub const SpellCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "spell-check", "regular");
pub const SpellCheck2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "spell-check-2", "regular");
pub const Spline: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "spline", "regular");
pub const SplinePointer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "spline-pointer", "regular");
pub const Split: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "split", "regular");
pub const Spool: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "spool", "regular");
pub const SportShoe: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sport-shoe", "regular");
pub const Spotlight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "spotlight", "regular");
pub const SprayCan: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "spray-can", "regular");
pub const Sprout: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sprout", "regular");
pub const Square: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square", "regular");
pub const SquareActivity: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-activity", "regular");
pub const SquareArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-down", "regular");
pub const SquareArrowDownEnter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-down-enter", "regular");
pub const SquareArrowDownExit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-down-exit", "regular");
pub const SquareArrowDownLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-down-left", "regular");
pub const SquareArrowDownLeftEnter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-down-left-enter", "regular");
pub const SquareArrowDownLeftExit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-down-left-exit", "regular");
pub const SquareArrowDownRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-down-right", "regular");
pub const SquareArrowDownRightEnter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-down-right-enter", "regular");
pub const SquareArrowDownRightExit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-down-right-exit", "regular");
pub const SquareArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-left", "regular");
pub const SquareArrowLeftEnter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-left-enter", "regular");
pub const SquareArrowLeftExit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-left-exit", "regular");
pub const SquareArrowRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-right", "regular");
pub const SquareArrowRightEnter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-right-enter", "regular");
pub const SquareArrowRightExit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-right-exit", "regular");
pub const SquareArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-up", "regular");
pub const SquareArrowUpEnter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-up-enter", "regular");
pub const SquareArrowUpExit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-up-exit", "regular");
pub const SquareArrowUpLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-up-left", "regular");
pub const SquareArrowUpLeftEnter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-up-left-enter", "regular");
pub const SquareArrowUpLeftExit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-up-left-exit", "regular");
pub const SquareArrowUpRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-up-right", "regular");
pub const SquareArrowUpRightEnter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-up-right-enter", "regular");
pub const SquareArrowUpRightExit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-arrow-up-right-exit", "regular");
pub const SquareAsterisk: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-asterisk", "regular");
pub const SquareAxisDashedHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-axis-dashed-horizontal", "regular");
pub const SquareAxisDashedVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-axis-dashed-vertical", "regular");
pub const SquareAxisHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-axis-horizontal", "regular");
pub const SquareAxisVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-axis-vertical", "regular");
pub const SquareBookmark: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-bookmark", "regular");
pub const SquareBottomDashedScissors: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-bottom-dashed-scissors", "regular");
pub const SquareChartGantt: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-chart-gantt", "regular");
pub const SquareCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-check", "regular");
pub const SquareCheckBig: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-check-big", "regular");
pub const SquareChevronDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-chevron-down", "regular");
pub const SquareChevronLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-chevron-left", "regular");
pub const SquareChevronRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-chevron-right", "regular");
pub const SquareChevronUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-chevron-up", "regular");
pub const SquareChevronsDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-chevrons-down", "regular");
pub const SquareChevronsLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-chevrons-left", "regular");
pub const SquareChevronsRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-chevrons-right", "regular");
pub const SquareChevronsUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-chevrons-up", "regular");
pub const SquareCode: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-code", "regular");
pub const SquareDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dashed", "regular");
pub const SquareDashedBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dashed-bottom", "regular");
pub const SquareDashedBottomCode: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dashed-bottom-code", "regular");
pub const SquareDashedKanban: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dashed-kanban", "regular");
pub const SquareDashedMousePointer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dashed-mouse-pointer", "regular");
pub const SquareDashedPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dashed-plus", "regular");
pub const SquareDashedSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dashed-search", "regular");
pub const SquareDashedText: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dashed-text", "regular");
pub const SquareDashedTopSolid: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dashed-top-solid", "regular");
pub const SquareDashedX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dashed-x", "regular");
pub const SquareDashedXCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dashed-x-corner", "regular");
pub const SquareDimensions: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dimensions", "regular");
pub const SquareDivide: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-divide", "regular");
pub const SquareDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-dot", "regular");
pub const SquareEqual: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-equal", "regular");
pub const SquareExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-exclamation-point", "regular");
pub const SquareFunction: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-function", "regular");
pub const SquareKanban: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-kanban", "regular");
pub const SquareKanbanPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-kanban-plus", "regular");
pub const SquareLetterA: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-a", "regular");
pub const SquareLetterB: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-b", "regular");
pub const SquareLetterC: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-c", "regular");
pub const SquareLetterD: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-d", "regular");
pub const SquareLetterE: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-e", "regular");
pub const SquareLetterF: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-f", "regular");
pub const SquareLetterG: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-g", "regular");
pub const SquareLetterH: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-h", "regular");
pub const SquareLetterI: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-i", "regular");
pub const SquareLetterJ: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-j", "regular");
pub const SquareLetterK: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-k", "regular");
pub const SquareLetterL: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-l", "regular");
pub const SquareLetterM: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-m", "regular");
pub const SquareLetterN: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-n", "regular");
pub const SquareLetterO: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-o", "regular");
pub const SquareLetterP: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-p", "regular");
pub const SquareLetterPOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-p-off", "regular");
pub const SquareLetterQ: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-q", "regular");
pub const SquareLetterR: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-r", "regular");
pub const SquareLetterS: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-s", "regular");
pub const SquareLetterT: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-t", "regular");
pub const SquareLetterU: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-u", "regular");
pub const SquareLetterV: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-v", "regular");
pub const SquareLetterW: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-w", "regular");
pub const SquareLetterX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-x", "regular");
pub const SquareLetterY: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-y", "regular");
pub const SquareLetterZ: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-letter-z", "regular");
pub const SquareLibrary: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-library", "regular");
pub const SquareList: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-list", "regular");
pub const SquareMenu: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-menu", "regular");
pub const SquareMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-minus", "regular");
pub const SquareMousePointer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-mouse-pointer", "regular");
pub const SquareOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-off", "regular");
pub const SquarePadding: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-padding", "regular");
pub const SquarePaddingBottom: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-padding-bottom", "regular");
pub const SquarePaddingHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-padding-horizontal", "regular");
pub const SquarePaddingLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-padding-left", "regular");
pub const SquarePaddingRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-padding-right", "regular");
pub const SquarePaddingTop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-padding-top", "regular");
pub const SquarePaddingVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-padding-vertical", "regular");
pub const SquarePause: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-pause", "regular");
pub const SquarePen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-pen", "regular");
pub const SquarePercent: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-percent", "regular");
pub const SquarePi: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-pi", "regular");
pub const SquarePilcrow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-pilcrow", "regular");
pub const SquarePlay: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-play", "regular");
pub const SquarePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-plus", "regular");
pub const SquarePlusCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-plus-corner", "regular");
pub const SquarePower: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-power", "regular");
pub const SquareRadical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-radical", "regular");
pub const SquareRoundCorner: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-round-corner", "regular");
pub const SquareScissors: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-scissors", "regular");
pub const SquareSigma: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-sigma", "regular");
pub const SquareSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-slash", "regular");
pub const SquareSparkles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-sparkles", "regular");
pub const SquareSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-square", "regular");
pub const SquareStack: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-stack", "regular");
pub const SquareStar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-star", "regular");
pub const SquareStop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-stop", "regular");
pub const SquareTerminal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-terminal", "regular");
pub const SquareText: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-text", "regular");
pub const SquareTextAlignBottomCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-text-align-bottom-center", "regular");
pub const SquareTextAlignBottomLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-text-align-bottom-left", "regular");
pub const SquareTextAlignBottomRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-text-align-bottom-right", "regular");
pub const SquareTextAlignMiddleCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-text-align-middle-center", "regular");
pub const SquareTextAlignMiddleLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-text-align-middle-left", "regular");
pub const SquareTextAlignMiddleRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-text-align-middle-right", "regular");
pub const SquareTextAlignTopCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-text-align-top-center", "regular");
pub const SquareTextAlignTopLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-text-align-top-left", "regular");
pub const SquareTextAlignTopRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-text-align-top-right", "regular");
pub const SquareUser: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-user", "regular");
pub const SquareUserRound: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-user-round", "regular");
pub const SquareX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "square-x", "regular");
pub const SquaresExclude: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "squares-exclude", "regular");
pub const SquaresIntersect: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "squares-intersect", "regular");
pub const SquaresSubtract: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "squares-subtract", "regular");
pub const SquaresUnite: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "squares-unite", "regular");
pub const Squircle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "squircle", "regular");
pub const SquircleDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "squircle-dashed", "regular");
pub const Squirrel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "squirrel", "regular");
pub const StairsArrowDownLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stairs-arrow-down-left", "regular");
pub const StairsArrowUpRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stairs-arrow-up-right", "regular");
pub const Stamp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stamp", "regular");
pub const Star: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "star", "regular");
pub const StarCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "star-check", "regular");
pub const StarHalf: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "star-half", "regular");
pub const StarMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "star-minus", "regular");
pub const StarOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "star-off", "regular");
pub const StarPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "star-plus", "regular");
pub const StarX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "star-x", "regular");
pub const SteeringWheel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "steering-wheel", "regular");
pub const StepBack: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "step-back", "regular");
pub const StepForward: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "step-forward", "regular");
pub const Stethoscope: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stethoscope", "regular");
pub const Sticker: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sticker", "regular");
pub const StickyNote: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sticky-note", "regular");
pub const StickyNoteCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sticky-note-check", "regular");
pub const StickyNoteMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sticky-note-minus", "regular");
pub const StickyNoteOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sticky-note-off", "regular");
pub const StickyNotePlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sticky-note-plus", "regular");
pub const StickyNoteX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sticky-note-x", "regular");
pub const StickyNotes: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sticky-notes", "regular");
pub const Stone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stone", "regular");
pub const Store: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "store", "regular");
pub const StretchHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stretch-horizontal", "regular");
pub const StretchVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stretch-vertical", "regular");
pub const Strikethrough: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "strikethrough", "regular");
pub const StrokeLineCapButt: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stroke-line-cap-butt", "regular");
pub const StrokeLineCapRound: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stroke-line-cap-round", "regular");
pub const StrokeLineCapSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stroke-line-cap-square", "regular");
pub const StrokeLineJoinBevel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stroke-line-join-bevel", "regular");
pub const StrokeLineJoinMiter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stroke-line-join-miter", "regular");
pub const StrokeLineJoinRound: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stroke-line-join-round", "regular");
pub const StrokeWidth: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "stroke-width", "regular");
pub const Subscript: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "subscript", "regular");
pub const Summary: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "summary", "regular");
pub const Sun: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sun", "regular");
pub const SunDim: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sun-dim", "regular");
pub const SunMedium: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sun-medium", "regular");
pub const SunMoon: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sun-moon", "regular");
pub const SunSnow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sun-snow", "regular");
pub const Sunrise: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sunrise", "regular");
pub const Sunset: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sunset", "regular");
pub const Superscript: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "superscript", "regular");
pub const SwatchBook: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "swatch-book", "regular");
pub const SwissFranc: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "swiss-franc", "regular");
pub const SwitchCamera: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "switch-camera", "regular");
pub const Sword: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "sword", "regular");
pub const Swords: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "swords", "regular");
pub const Syringe: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "syringe", "regular");
pub const Table: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "table", "regular");
pub const Table2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "table-2", "regular");
pub const TableCellsMerge: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "table-cells-merge", "regular");
pub const TableCellsSplit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "table-cells-split", "regular");
pub const TableColumnsSplit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "table-columns-split", "regular");
pub const TableOfContents: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "table-of-contents", "regular");
pub const TableProperties: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "table-properties", "regular");
pub const TableRowsSplit: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "table-rows-split", "regular");
pub const TableTennis: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "table-tennis", "regular");
pub const Tablet: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tablet", "regular");
pub const TabletSmartphone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tablet-smartphone", "regular");
pub const Tablets: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tablets", "regular");
pub const Tag: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tag", "regular");
pub const TagPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tag-plus", "regular");
pub const TagX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tag-x", "regular");
pub const Tags: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tags", "regular");
pub const Tally1: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tally-1", "regular");
pub const Tally2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tally-2", "regular");
pub const Tally3: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tally-3", "regular");
pub const Tally4: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tally-4", "regular");
pub const Tally5: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tally-5", "regular");
pub const Tangent: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tangent", "regular");
pub const Target: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "target", "regular");
pub const Telescope: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "telescope", "regular");
pub const TennisBall: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tennis-ball", "regular");
pub const Tent: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tent", "regular");
pub const TentTree: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tent-tree", "regular");
pub const Terminal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "terminal", "regular");
pub const TestTube: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "test-tube", "regular");
pub const TestTubeDiagonal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "test-tube-diagonal", "regular");
pub const TestTubes: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "test-tubes", "regular");
pub const TextAlignCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-align-center", "regular");
pub const TextAlignEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-align-end", "regular");
pub const TextAlignJustify: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-align-justify", "regular");
pub const TextAlignJustifyCenter: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-align-justify-center", "regular");
pub const TextAlignJustifyEnd: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-align-justify-end", "regular");
pub const TextAlignJustifyStart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-align-justify-start", "regular");
pub const TextAlignStart: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-align-start", "regular");
pub const TextCursor: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-cursor", "regular");
pub const TextCursorInput: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-cursor-input", "regular");
pub const TextInitial: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-initial", "regular");
pub const TextPen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-pen", "regular");
pub const TextQuote: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-quote", "regular");
pub const TextSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-search", "regular");
pub const TextWrap: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "text-wrap", "regular");
pub const Theater: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "theater", "regular");
pub const Thermometer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "thermometer", "regular");
pub const ThermometerSnowflake: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "thermometer-snowflake", "regular");
pub const ThermometerSun: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "thermometer-sun", "regular");
pub const ThumbsDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "thumbs-down", "regular");
pub const ThumbsUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "thumbs-up", "regular");
pub const TicTacToe: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tic-tac-toe", "regular");
pub const Ticket: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ticket", "regular");
pub const TicketCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ticket-check", "regular");
pub const TicketMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ticket-minus", "regular");
pub const TicketPercent: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ticket-percent", "regular");
pub const TicketPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ticket-plus", "regular");
pub const TicketSlash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ticket-slash", "regular");
pub const TicketX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ticket-x", "regular");
pub const Tickets: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tickets", "regular");
pub const TicketsPlane: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tickets-plane", "regular");
pub const Timeline: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "timeline", "regular");
pub const Timer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "timer", "regular");
pub const TimerOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "timer-off", "regular");
pub const TimerReset: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "timer-reset", "regular");
pub const ToggleLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "toggle-left", "regular");
pub const ToggleRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "toggle-right", "regular");
pub const Toilet: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "toilet", "regular");
pub const Tombstone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tombstone", "regular");
pub const ToolCase: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tool-case", "regular");
pub const Toolbox: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "toolbox", "regular");
pub const Toothbrush: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "toothbrush", "regular");
pub const ToothbrushSparkles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "toothbrush-sparkles", "regular");
pub const Tornado: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tornado", "regular");
pub const Torus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "torus", "regular");
pub const Touchpad: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "touchpad", "regular");
pub const TouchpadOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "touchpad-off", "regular");
pub const TowelRack: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "towel-rack", "regular");
pub const TowerControl: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tower-control", "regular");
pub const ToyBrick: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "toy-brick", "regular");
pub const Tractor: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tractor", "regular");
pub const TrafficCone: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "traffic-cone", "regular");
pub const Trailer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "trailer", "regular");
pub const TrainFront: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "train-front", "regular");
pub const TrainFrontTunnel: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "train-front-tunnel", "regular");
pub const TrainHighSpeed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "train-high-speed", "regular");
pub const TrainTrack: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "train-track", "regular");
pub const TramFront: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tram-front", "regular");
pub const Transgender: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "transgender", "regular");
pub const Trash: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "trash", "regular");
pub const TrashLeaf: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "trash-leaf", "regular");
pub const TrashOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "trash-off", "regular");
pub const TreeDeciduous: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tree-deciduous", "regular");
pub const TreePalm: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tree-palm", "regular");
pub const TreePine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tree-pine", "regular");
pub const Trees: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "trees", "regular");
pub const TrendingDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "trending-down", "regular");
pub const TrendingUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "trending-up", "regular");
pub const TrendingUpDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "trending-up-down", "regular");
pub const Triangle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "triangle", "regular");
pub const TriangleDashed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "triangle-dashed", "regular");
pub const TriangleExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "triangle-exclamation-point", "regular");
pub const TriangleRight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "triangle-right", "regular");
pub const Trophy: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "trophy", "regular");
pub const Truck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "truck", "regular");
pub const TruckElectric: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "truck-electric", "regular");
pub const TubeLotion: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tube-lotion", "regular");
pub const TurkishLira: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "turkish-lira", "regular");
pub const Turntable: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "turntable", "regular");
pub const Turtle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "turtle", "regular");
pub const Tv: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tv", "regular");
pub const TvMinimal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tv-minimal", "regular");
pub const TvMinimalPlay: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "tv-minimal-play", "regular");
pub const Type: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "type", "regular");
pub const TypeOutline: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "type-outline", "regular");
pub const Umbrella: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "umbrella", "regular");
pub const UmbrellaOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "umbrella-off", "regular");
pub const Underline: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "underline", "regular");
pub const Undo: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "undo", "regular");
pub const Undo2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "undo-2", "regular");
pub const UndoDot: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "undo-dot", "regular");
pub const Ungroup: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "ungroup", "regular");
pub const University: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "university", "regular");
pub const Unplug: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "unplug", "regular");
pub const Upload: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "upload", "regular");
pub const Usb: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "usb", "regular");
pub const UsbCPort: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "usb-c-port", "regular");
pub const User: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user", "regular");
pub const UserCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-check", "regular");
pub const UserCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-cog", "regular");
pub const UserExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-exclamation-point", "regular");
pub const UserGroup: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-group", "regular");
pub const UserKey: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-key", "regular");
pub const UserLock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-lock", "regular");
pub const UserMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-minus", "regular");
pub const UserPen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-pen", "regular");
pub const UserPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-plus", "regular");
pub const UserRound: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round", "regular");
pub const UserRoundArrowLeft: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-arrow-left", "regular");
pub const UserRoundCheck: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-check", "regular");
pub const UserRoundClock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-clock", "regular");
pub const UserRoundCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-cog", "regular");
pub const UserRoundExclamationPoint: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-exclamation-point", "regular");
pub const UserRoundGroup: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-group", "regular");
pub const UserRoundKey: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-key", "regular");
pub const UserRoundMinus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-minus", "regular");
pub const UserRoundPen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-pen", "regular");
pub const UserRoundPlus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-plus", "regular");
pub const UserRoundSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-search", "regular");
pub const UserRoundShield: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-shield", "regular");
pub const UserRoundStar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-star", "regular");
pub const UserRoundStethoscope: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-stethoscope", "regular");
pub const UserRoundX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-round-x", "regular");
pub const UserSearch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-search", "regular");
pub const UserShield: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-shield", "regular");
pub const UserStar: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-star", "regular");
pub const UserX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "user-x", "regular");
pub const Users: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "users", "regular");
pub const UsersCollaboration: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "users-collaboration", "regular");
pub const UsersRound: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "users-round", "regular");
pub const UsersRoundCollaboration: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "users-round-collaboration", "regular");
pub const Utensils: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "utensils", "regular");
pub const UtensilsCrossed: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "utensils-crossed", "regular");
pub const UtilityPole: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "utility-pole", "regular");
pub const Van: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "van", "regular");
pub const Variable: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "variable", "regular");
pub const Vault: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "vault", "regular");
pub const VectorPolygon: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "vector-polygon", "regular");
pub const VectorSquare: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "vector-square", "regular");
pub const Vegan: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "vegan", "regular");
pub const VenetianMask: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "venetian-mask", "regular");
pub const Venus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "venus", "regular");
pub const VenusAndMars: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "venus-and-mars", "regular");
pub const Vibrate: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "vibrate", "regular");
pub const VibrateOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "vibrate-off", "regular");
pub const Video: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "video", "regular");
pub const VideoOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "video-off", "regular");
pub const Videotape: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "videotape", "regular");
pub const View: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "view", "regular");
pub const Virus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "virus", "regular");
pub const VirusOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "virus-off", "regular");
pub const Voicemail: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "voicemail", "regular");
pub const Volleyball: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "volleyball", "regular");
pub const Volume: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "volume", "regular");
pub const Volume1: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "volume-1", "regular");
pub const Volume2: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "volume-2", "regular");
pub const VolumeOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "volume-off", "regular");
pub const VolumeX: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "volume-x", "regular");
pub const Vote: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "vote", "regular");
pub const Wallet: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wallet", "regular");
pub const WalletCards: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wallet-cards", "regular");
pub const WalletMinimal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wallet-minimal", "regular");
pub const Wallpaper: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wallpaper", "regular");
pub const Wand: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wand", "regular");
pub const WandSparkles: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wand-sparkles", "regular");
pub const Warehouse: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "warehouse", "regular");
pub const WarehouseWaves: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "warehouse-waves", "regular");
pub const WashingMachine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "washing-machine", "regular");
pub const Watch: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "watch", "regular");
pub const WavesArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "waves-arrow-down", "regular");
pub const WavesArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "waves-arrow-up", "regular");
pub const WavesHorizontal: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "waves-horizontal", "regular");
pub const WavesLadder: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "waves-ladder", "regular");
pub const WavesVertical: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "waves-vertical", "regular");
pub const Waypoints: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "waypoints", "regular");
pub const Webcam: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "webcam", "regular");
pub const WebcamOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "webcam-off", "regular");
pub const Webhook: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "webhook", "regular");
pub const WebhookOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "webhook-off", "regular");
pub const Weight: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "weight", "regular");
pub const WeightTilde: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "weight-tilde", "regular");
pub const Wheat: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wheat", "regular");
pub const WheatOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wheat-off", "regular");
pub const Whistle: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "whistle", "regular");
pub const WholeWord: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "whole-word", "regular");
pub const Wifi: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wifi", "regular");
pub const WifiCog: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wifi-cog", "regular");
pub const WifiHigh: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wifi-high", "regular");
pub const WifiLock: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wifi-lock", "regular");
pub const WifiLow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wifi-low", "regular");
pub const WifiOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wifi-off", "regular");
pub const WifiPen: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wifi-pen", "regular");
pub const WifiSync: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wifi-sync", "regular");
pub const WifiZero: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wifi-zero", "regular");
pub const Wind: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wind", "regular");
pub const WindArrowDown: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wind-arrow-down", "regular");
pub const WindArrowUp: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wind-arrow-up", "regular");
pub const Wine: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wine", "regular");
pub const WineOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wine-off", "regular");
pub const Workflow: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "workflow", "regular");
pub const Worm: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "worm", "regular");
pub const Wrench: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wrench", "regular");
pub const WrenchOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "wrench-off", "regular");
pub const X: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "x", "regular");
pub const XLineTop: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "x-line-top", "regular");
pub const Zap: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zap", "regular");
pub const ZapOff: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zap-off", "regular");
pub const ZodiacAquarius: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-aquarius", "regular");
pub const ZodiacAries: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-aries", "regular");
pub const ZodiacCancer: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-cancer", "regular");
pub const ZodiacCapricorn: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-capricorn", "regular");
pub const ZodiacGemini: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-gemini", "regular");
pub const ZodiacLeo: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-leo", "regular");
pub const ZodiacLibra: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-libra", "regular");
pub const ZodiacOphiuchus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-ophiuchus", "regular");
pub const ZodiacPisces: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-pisces", "regular");
pub const ZodiacSagittarius: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-sagittarius", "regular");
pub const ZodiacScorpio: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-scorpio", "regular");
pub const ZodiacTaurus: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-taurus", "regular");
pub const ZodiacVirgo: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zodiac-virgo", "regular");
pub const ZoomIn: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zoom-in", "regular");
pub const ZoomOut: super::PackIcon = super::PackIcon::new(super::IconPack::Lucide, "zoom-out", "regular");
