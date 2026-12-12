// fluent icons (pinned upstream: https://github.com/microsoft/fluentui-system-icons, license: MIT).

pub const BLOB: &[u8] = include_bytes!("../../assets/icons/fluent.blob");

/// (key `<style>/<name>`, byte offset, byte length), sorted by key.
pub const INDEX: &[(&str, u32, u32)] = &[
    ("filled/access_time", 0, 1724),
    ("filled/accessibility", 1724, 1136),
    ("filled/accessibility_checkmark", 2860, 1579),
    ("filled/accessibility_error", 4439, 1632),
    ("filled/accessibility_more", 6071, 1746),
    ("filled/accessibility_question_mark", 7817, 2011),
    ("filled/add", 9828, 574),
    ("filled/add_circle", 10402, 634),
    ("filled/add_square", 11036, 602),
    ("filled/add_square_multiple", 11638, 820),
    ("filled/add_starburst", 12458, 1993),
    ("filled/add_subtract_circle", 14451, 840),
    ("filled/agents", 15291, 1241),
    ("filled/agents_add", 16532, 1788),
    ("filled/agents_person", 18320, 1554),
    ("filled/agents_sync", 19874, 2211),
    ("filled/airplane", 22085, 1147),
    ("filled/airplane_landing", 23232, 869),
    ("filled/airplane_take_off", 24101, 1140),
    ("filled/album", 25241, 554),
    ("filled/album_add", 25795, 1182),
    ("filled/album_subtract", 26977, 960),
    ("filled/alert", 27937, 613),
    ("filled/alert_badge", 28550, 876),
    ("filled/alert_off", 29426, 934),
    ("filled/alert_on", 30360, 1509),
    ("filled/alert_snooze", 31869, 1884),
    ("filled/alert_urgent", 33753, 1447),
    ("filled/align_bottom", 35200, 592),
    ("filled/align_center_horizontal", 35792, 628),
    ("filled/align_center_vertical", 36420, 628),
    ("filled/align_left", 37048, 581),
    ("filled/align_right", 37629, 592),
    ("filled/align_space_evenly_horizontal", 38221, 558),
    ("filled/align_space_evenly_vertical", 38779, 548),
    ("filled/align_straighten", 39327, 1076),
    ("filled/align_top", 40403, 583),
    ("filled/animal_cat", 40986, 1331),
    ("filled/animal_dog", 42317, 2404),
    ("filled/animal_paw_print", 44721, 907),
    ("filled/animal_rabbit", 45628, 1198),
    ("filled/animal_turtle", 46826, 2035),
    ("filled/app_folder", 48861, 1208),
    ("filled/app_generic", 50069, 857),
    ("filled/app_recent", 50926, 610),
    ("filled/app_store", 51536, 1429),
    ("filled/app_title", 52965, 480),
    ("filled/approvals_app", 53445, 1112),
    ("filled/apps", 54557, 892),
    ("filled/apps_add_in", 55449, 955),
    ("filled/apps_add_in_off", 56404, 1258),
    ("filled/apps_list", 57662, 1463),
    ("filled/apps_list_detail", 59125, 1034),
    ("filled/archive", 60159, 510),
    ("filled/archive_arrow_back", 60669, 1181),
    ("filled/archive_clock", 61850, 961),
    ("filled/archive_multiple", 62811, 751),
    ("filled/archive_settings", 63562, 1662),
    ("filled/arrow_autofit_content", 65224, 1297),
    ("filled/arrow_autofit_down", 66521, 777),
    ("filled/arrow_autofit_height", 67298, 1219),
    ("filled/arrow_autofit_height_dotted", 68517, 1476),
    ("filled/arrow_autofit_height_in", 69993, 1191),
    ("filled/arrow_autofit_up", 71184, 868),
    ("filled/arrow_autofit_width", 72052, 1200),
    ("filled/arrow_autofit_width_dotted", 73252, 1449),
    ("filled/arrow_between_down", 74701, 1117),
    ("filled/arrow_bidirectional_left_right", 75818, 765),
    ("filled/arrow_bidirectional_up_down", 76583, 794),
    ("filled/arrow_bounce", 77377, 525),
    ("filled/arrow_circle_down", 77902, 830),
    ("filled/arrow_circle_down_double", 78732, 1370),
    ("filled/arrow_circle_down_right", 80102, 587),
    ("filled/arrow_circle_down_split", 80689, 1484),
    ("filled/arrow_circle_left", 82173, 785),
    ("filled/arrow_circle_right", 82958, 935),
    ("filled/arrow_circle_up", 83893, 831),
    ("filled/arrow_circle_up_left", 84724, 610),
    ("filled/arrow_circle_up_right", 85334, 609),
    ("filled/arrow_circle_up_sparkle", 85943, 3991),
    ("filled/arrow_clockwise", 89934, 687),
    ("filled/arrow_clockwise_dashes", 90621, 2286),
    ("filled/arrow_clockwise_dashes_settings", 92907, 2755),
    ("filled/arrow_collapse_all", 95662, 742),
    ("filled/arrow_counterclockwise", 96404, 675),
    ("filled/arrow_counterclockwise_dashes", 97079, 2338),
    ("filled/arrow_counterclockwise_info", 99417, 1206),
    ("filled/arrow_curve_down_left", 100623, 822),
    ("filled/arrow_down", 101445, 534),
    ("filled/arrow_down_exclamation", 101979, 1001),
    ("filled/arrow_down_left", 102980, 479),
    ("filled/arrow_down_right", 103459, 486),
    ("filled/arrow_download", 103945, 620),
    ("filled/arrow_download_off", 104565, 984),
    ("filled/arrow_enter_left", 105549, 865),
    ("filled/arrow_enter_up", 106414, 883),
    ("filled/arrow_exit", 107297, 751),
    ("filled/arrow_expand", 108048, 1580),
    ("filled/arrow_expand_all", 109628, 736),
    ("filled/arrow_export", 110364, 882),
    ("filled/arrow_export_ltr", 111246, 882),
    ("filled/arrow_export_rtl", 112128, 941),
    ("filled/arrow_export_up", 113069, 677),
    ("filled/arrow_fit", 113746, 1232),
    ("filled/arrow_fit_in", 114978, 1232),
    ("filled/arrow_flow_diagonal_up_right", 116210, 505),
    ("filled/arrow_flow_square_multiple", 116715, 1321),
    ("filled/arrow_flow_up_right", 118036, 763),
    ("filled/arrow_flow_up_right_rectangle_multiple", 118799, 1103),
    ("filled/arrow_forward", 119902, 566),
    ("filled/arrow_forward_down_lightning", 120468, 1006),
    ("filled/arrow_forward_down_person", 121474, 874),
    ("filled/arrow_hook_down_left", 122348, 805),
    ("filled/arrow_hook_down_right", 123153, 744),
    ("filled/arrow_hook_up_left", 123897, 810),
    ("filled/arrow_hook_up_right", 124707, 744),
    ("filled/arrow_import", 125451, 843),
    ("filled/arrow_left", 126294, 562),
    ("filled/arrow_maximize", 126856, 522),
    ("filled/arrow_maximize_top_left_bottom_right", 127378, 520),
    ("filled/arrow_maximize_vertical", 127898, 1264),
    ("filled/arrow_minimize", 129162, 1115),
    ("filled/arrow_minimize_top_left_bottom_right", 130277, 1103),
    ("filled/arrow_minimize_vertical", 131380, 1009),
    ("filled/arrow_move", 132389, 1829),
    ("filled/arrow_next", 134218, 655),
    ("filled/arrow_outline_down_left", 134873, 497),
    ("filled/arrow_outline_up_right", 135370, 496),
    ("filled/arrow_paragraph", 135866, 1073),
    ("filled/arrow_previous", 136939, 649),
    ("filled/arrow_redo", 137588, 875),
    ("filled/arrow_repeat_1", 138463, 2279),
    ("filled/arrow_repeat_all", 140742, 1636),
    ("filled/arrow_repeat_all_off", 142378, 2108),
    ("filled/arrow_reply", 144486, 573),
    ("filled/arrow_reply_all", 145059, 889),
    ("filled/arrow_reply_down", 145948, 599),
    ("filled/arrow_reset", 146547, 776),
    ("filled/arrow_right", 147323, 532),
    ("filled/arrow_rotate_clockwise", 147855, 753),
    ("filled/arrow_rotate_counterclockwise", 148608, 745),
    ("filled/arrow_routing", 149353, 763),
    ("filled/arrow_routing_rectangle_multiple", 150116, 1103),
    ("filled/arrow_shuffle", 151219, 1590),
    ("filled/arrow_shuffle_off", 152809, 1706),
    ("filled/arrow_sort", 154515, 1170),
    ("filled/arrow_sort_down", 155685, 673),
    ("filled/arrow_sort_down_lines", 156358, 849),
    ("filled/arrow_sort_up", 157207, 697),
    ("filled/arrow_sort_up_lines", 157904, 870),
    ("filled/arrow_split", 158774, 1008),
    ("filled/arrow_square_down", 159782, 782),
    ("filled/arrow_square_up_right", 160564, 645),
    ("filled/arrow_step_in", 161209, 635),
    ("filled/arrow_step_in_diagonal_down_left", 161844, 563),
    ("filled/arrow_step_in_left", 162407, 642),
    ("filled/arrow_step_in_right", 163049, 646),
    ("filled/arrow_step_out", 163695, 653),
    ("filled/arrow_swap", 164348, 1260),
    ("filled/arrow_sync", 165608, 1308),
    ("filled/arrow_sync_checkmark", 166916, 1749),
    ("filled/arrow_sync_circle", 168665, 1139),
    ("filled/arrow_sync_dismiss", 169804, 1941),
    ("filled/arrow_trending", 171745, 788),
    ("filled/arrow_trending_checkmark", 172533, 1156),
    ("filled/arrow_trending_down", 173689, 819),
    ("filled/arrow_trending_lines", 174508, 1071),
    ("filled/arrow_trending_settings", 175579, 1740),
    ("filled/arrow_trending_sparkle", 177319, 3313),
    ("filled/arrow_trending_text", 180632, 1129),
    ("filled/arrow_trending_wrench", 181761, 1260),
    ("filled/arrow_turn_bidirectional_down_right", 183021, 894),
    ("filled/arrow_turn_right", 183915, 619),
    ("filled/arrow_undo", 184534, 1031),
    ("filled/arrow_up", 185565, 561),
    ("filled/arrow_up_exclamation", 186126, 1009),
    ("filled/arrow_up_left", 187135, 404),
    ("filled/arrow_up_right", 187539, 411),
    ("filled/arrow_up_right_dashes", 187950, 895),
    ("filled/arrow_up_square_settings", 188845, 2022),
    ("filled/arrow_upload", 190867, 649),
    ("filled/arrows_bidirectional", 191516, 597),
    ("filled/attach", 192113, 1104),
    ("filled/attach_arrow_right", 193217, 1799),
    ("filled/attach_text", 195016, 1298),
    ("filled/auto_fit_height", 196314, 1430),
    ("filled/auto_fit_width", 197744, 1437),
    ("filled/autocorrect", 199181, 1145),
    ("filled/autopilot", 200326, 970),
    ("filled/autopilot_face", 201296, 2525),
    ("filled/autosum", 203821, 603),
    ("filled/backpack", 204424, 965),
    ("filled/backpack_add", 205389, 1709),
    ("filled/backspace", 207098, 1113),
    ("filled/badge", 208211, 596),
    ("filled/balloon", 208807, 896),
    ("filled/barcode_scanner", 209703, 1504),
    ("filled/barcode_scanner_add", 211207, 1809),
    ("filled/barcode_scanner_dismiss", 213016, 1916),
    ("filled/battery_0", 214932, 478),
    ("filled/battery_1", 215410, 655),
    ("filled/battery_10", 216065, 688),
    ("filled/battery_2", 216753, 655),
    ("filled/battery_3", 217408, 655),
    ("filled/battery_4", 218063, 640),
    ("filled/battery_5", 218703, 625),
    ("filled/battery_6", 219328, 688),
    ("filled/battery_7", 220016, 688),
    ("filled/battery_8", 220704, 688),
    ("filled/battery_9", 221392, 690),
    ("filled/battery_charge", 222082, 933),
    ("filled/battery_checkmark", 223015, 994),
    ("filled/battery_saver", 224009, 1919),
    ("filled/battery_warning", 225928, 1299),
    ("filled/beach", 227227, 1830),
    ("filled/beaker", 229057, 576),
    ("filled/beaker_add", 229633, 1288),
    ("filled/beaker_dismiss", 230921, 1637),
    ("filled/beaker_edit", 232558, 927),
    ("filled/bed", 233485, 818),
    ("filled/bench", 234303, 482),
    ("filled/bin_full", 234785, 821),
    ("filled/bin_recycle", 235606, 1539),
    ("filled/bin_recycle_full", 237145, 1822),
    ("filled/binder_triangle", 238967, 980),
    ("filled/bluetooth", 239947, 917),
    ("filled/bluetooth_connected", 240864, 1150),
    ("filled/bluetooth_disabled", 242014, 985),
    ("filled/bluetooth_searching", 242999, 1662),
    ("filled/blur", 244661, 555),
    ("filled/board", 245216, 348),
    ("filled/board_heart", 245564, 1309),
    ("filled/board_split", 246873, 383),
    ("filled/book", 247256, 509),
    ("filled/book_add", 247765, 1102),
    ("filled/book_arrow_clockwise", 248867, 1285),
    ("filled/book_clock", 250152, 892),
    ("filled/book_coins", 251044, 1230),
    ("filled/book_compass", 252274, 1125),
    ("filled/book_contacts", 253399, 630),
    ("filled/book_database", 254029, 1313),
    ("filled/book_exclamation_mark", 255342, 719),
    ("filled/book_globe", 256061, 1718),
    ("filled/book_information", 257779, 691),
    ("filled/book_letter", 258470, 779),
    ("filled/book_number", 259249, 1765),
    ("filled/book_open", 261014, 539),
    ("filled/book_open_globe", 261553, 1945),
    ("filled/book_open_lightbulb", 263498, 926),
    ("filled/book_open_microphone", 264424, 1174),
    ("filled/book_pulse", 265598, 931),
    ("filled/book_question_mark", 266529, 1664),
    ("filled/book_question_mark_rtl", 268193, 1705),
    ("filled/book_search", 269898, 943),
    ("filled/book_star", 270841, 1208),
    ("filled/book_theta", 272049, 923),
    ("filled/book_toolbox", 272972, 1115),
    ("filled/bookmark", 274087, 372),
    ("filled/bookmark_add", 274459, 1120),
    ("filled/bookmark_multiple", 275579, 761),
    ("filled/bookmark_off", 276340, 717),
    ("filled/bookmark_search", 277057, 1004),
    ("filled/border_all", 278061, 428),
    ("filled/border_bottom", 278489, 1031),
    ("filled/border_bottom_double", 279520, 1042),
    ("filled/border_bottom_thick", 280562, 1145),
    ("filled/border_inside", 281707, 1510),
    ("filled/border_left", 283217, 1050),
    ("filled/border_left_right", 284267, 818),
    ("filled/border_none", 285085, 1266),
    ("filled/border_outside", 286351, 372),
    ("filled/border_outside_thick", 286723, 452),
    ("filled/border_right", 287175, 1032),
    ("filled/border_top", 288207, 1047),
    ("filled/border_top_bottom", 289254, 812),
    ("filled/border_top_bottom_double", 290066, 823),
    ("filled/border_top_bottom_thick", 290889, 926),
    ("filled/bot", 291815, 1305),
    ("filled/bot_add", 293120, 1885),
    ("filled/bot_sparkle", 295005, 4639),
    ("filled/bow_tie", 299644, 1481),
    ("filled/bowl_chopsticks", 301125, 724),
    ("filled/bowl_salad", 301849, 1961),
    ("filled/box", 303810, 734),
    ("filled/box_arrow_left", 304544, 1650),
    ("filled/box_arrow_up", 306194, 1653),
    ("filled/box_checkmark", 307847, 1284),
    ("filled/box_dismiss", 309131, 1485),
    ("filled/box_edit", 310616, 1073),
    ("filled/box_multiple", 311689, 1661),
    ("filled/box_multiple_arrow_left", 313350, 2213),
    ("filled/box_multiple_arrow_right", 315563, 2227),
    ("filled/box_multiple_checkmark", 317790, 2128),
    ("filled/box_multiple_search", 319918, 2169),
    ("filled/box_search", 322087, 1189),
    ("filled/box_toolbox", 323276, 1665),
    ("filled/braces", 324941, 1115),
    ("filled/braces_variable", 326056, 1620),
    ("filled/brain", 327676, 796),
    ("filled/brain_circuit", 328472, 1825),
    ("filled/brain_sparkle", 330297, 3691),
    ("filled/branch", 333988, 642),
    ("filled/branch_compare", 334630, 1179),
    ("filled/branch_fork", 335809, 612),
    ("filled/branch_fork_hint", 336421, 2116),
    ("filled/branch_fork_link", 338537, 1572),
    ("filled/breakout_room", 340109, 530),
    ("filled/briefcase", 340639, 879),
    ("filled/briefcase_medical", 341518, 859),
    ("filled/briefcase_off", 342377, 1175),
    ("filled/briefcase_person", 343552, 1326),
    ("filled/briefcase_search", 344878, 1434),
    ("filled/brightness_high", 346312, 1875),
    ("filled/brightness_low", 348187, 1923),
    ("filled/broad_activity_feed", 350110, 776),
    ("filled/broom", 350886, 800),
    ("filled/bug", 351686, 2219),
    ("filled/building", 353905, 1407),
    ("filled/building_bank", 355312, 856),
    ("filled/building_bank_link", 356168, 1952),
    ("filled/building_bank_toolbox", 358120, 1531),
    ("filled/building_cloud", 359651, 1825),
    ("filled/building_desktop", 361476, 3918),
    ("filled/building_factory", 365394, 806),
    ("filled/building_government", 366200, 1428),
    ("filled/building_government_search", 367628, 1904),
    ("filled/building_home", 369532, 1780),
    ("filled/building_lighthouse", 371312, 1387),
    ("filled/building_mosque", 372699, 1465),
    ("filled/building_multiple", 374164, 1798),
    ("filled/building_people", 375962, 1737),
    ("filled/building_retail", 377699, 911),
    ("filled/building_retail_money", 378610, 1352),
    ("filled/building_retail_more", 379962, 882),
    ("filled/building_retail_shield", 380844, 1281),
    ("filled/building_retail_toolbox", 382125, 1533),
    ("filled/building_shop", 383658, 1968),
    ("filled/building_skyscraper", 385626, 1874),
    ("filled/building_swap", 387500, 1981),
    ("filled/building_townhouse", 389481, 1407),
    ("filled/calculator", 390888, 1275),
    ("filled/calculator_arrow_clockwise", 392163, 1519),
    ("filled/calculator_multiple", 393682, 1812),
    ("filled/calendar", 395494, 1024),
    ("filled/calendar_3_day", 396518, 945),
    ("filled/calendar_add", 397463, 1120),
    ("filled/calendar_agenda", 398583, 949),
    ("filled/calendar_agenda_clock", 399532, 1200),
    ("filled/calendar_arrow_counterclockwise", 400732, 1451),
    ("filled/calendar_arrow_down", 402183, 882),
    ("filled/calendar_arrow_repeat_all", 403065, 1737),
    ("filled/calendar_arrow_right", 404802, 882),
    ("filled/calendar_assistant", 405684, 892),
    ("filled/calendar_cancel", 406576, 1034),
    ("filled/calendar_chat", 407610, 1245),
    ("filled/calendar_checkmark", 408855, 819),
    ("filled/calendar_checkmark_center", 409674, 636),
    ("filled/calendar_checkmark_sparkle", 410310, 3753),
    ("filled/calendar_clock", 414063, 684),
    ("filled/calendar_data_bar", 414747, 868),
    ("filled/calendar_date", 415615, 1512),
    ("filled/calendar_day", 417127, 695),
    ("filled/calendar_edit", 417822, 1508),
    ("filled/calendar_empty", 419330, 300),
    ("filled/calendar_error", 419630, 825),
    ("filled/calendar_eye", 420455, 909),
    ("filled/calendar_link", 421364, 1347),
    ("filled/calendar_lock", 422711, 823),
    ("filled/calendar_ltr", 423534, 1024),
    ("filled/calendar_month", 424558, 991),
    ("filled/calendar_multiple", 425549, 553),
    ("filled/calendar_note", 426102, 709),
    ("filled/calendar_person", 426811, 749),
    ("filled/calendar_play", 427560, 1365),
    ("filled/calendar_question_mark", 428925, 1369),
    ("filled/calendar_record", 430294, 785),
    ("filled/calendar_reply", 431079, 964),
    ("filled/calendar_rtl", 432043, 1031),
    ("filled/calendar_settings", 433074, 1444),
    ("filled/calendar_shield", 434518, 1295),
    ("filled/calendar_sparkle", 435813, 3358),
    ("filled/calendar_star", 439171, 989),
    ("filled/calendar_sync", 440160, 1356),
    ("filled/calendar_template", 441516, 733),
    ("filled/calendar_today", 442249, 1349),
    ("filled/calendar_toolbox", 443598, 1076),
    ("filled/calendar_video", 444674, 728),
    ("filled/calendar_week_numbers", 445402, 915),
    ("filled/calendar_week_start", 446317, 418),
    ("filled/calendar_work_week", 446735, 458),
    ("filled/call", 447193, 723),
    ("filled/call_add", 447916, 1397),
    ("filled/call_checkmark", 449313, 1075),
    ("filled/call_chevron_down", 450388, 1038),
    ("filled/call_dismiss", 451426, 1239),
    ("filled/call_end", 452665, 717),
    ("filled/call_forward", 453382, 1275),
    ("filled/call_inbound", 454657, 1423),
    ("filled/call_missed", 456080, 1425),
    ("filled/call_outbound", 457505, 1404),
    ("filled/call_park", 458909, 1202),
    ("filled/call_pause", 460111, 1076),
    ("filled/call_prohibited", 461187, 1200),
    ("filled/call_rectangle_landscape", 462387, 1077),
    ("filled/call_square", 463464, 1077),
    ("filled/call_transfer", 464541, 1350),
    ("filled/call_warning", 465891, 1349),
    ("filled/calligraphy_pen", 467240, 833),
    ("filled/camera", 468073, 806),
    ("filled/camera_add", 468879, 1852),
    ("filled/camera_arrow_up", 470731, 1402),
    ("filled/camera_dome", 472133, 728),
    ("filled/camera_off", 472861, 1139),
    ("filled/camera_sparkles", 474000, 4550),
    ("filled/camera_switch", 478550, 2838),
    ("filled/card_ui", 481388, 686),
    ("filled/card_ui_info", 482074, 1032),
    ("filled/card_ui_portrait_flip", 483106, 1626),
    ("filled/caret_down", 484732, 307),
    ("filled/caret_down_right", 485039, 322),
    ("filled/caret_left", 485361, 317),
    ("filled/caret_right", 485678, 310),
    ("filled/caret_up", 485988, 333),
    ("filled/cart", 486321, 875),
    ("filled/cast", 487196, 1085),
    ("filled/cast_multiple", 488281, 1247),
    ("filled/catch_up", 489528, 881),
    ("filled/cellular_3g", 490409, 3650),
    ("filled/cellular_4g", 494059, 3057),
    ("filled/cellular_5g", 497116, 3085),
    ("filled/cellular_data_1", 500201, 813),
    ("filled/cellular_data_2", 501014, 672),
    ("filled/cellular_data_3", 501686, 531),
    ("filled/cellular_data_4", 502217, 406),
    ("filled/cellular_data_5", 502623, 270),
    ("filled/cellular_off", 502893, 1040),
    ("filled/cellular_warning", 503933, 1475),
    ("filled/center_horizontal", 505408, 566),
    ("filled/center_vertical", 505974, 567),
    ("filled/certificate", 506541, 1126),
    ("filled/certificate_off", 507667, 1282),
    ("filled/channel", 508949, 1199),
    ("filled/channel_add", 510148, 1736),
    ("filled/channel_alert", 511884, 1932),
    ("filled/channel_arrow_left", 513816, 2031),
    ("filled/channel_arrow_right", 515847, 1646),
    ("filled/channel_dismiss", 517493, 2247),
    ("filled/channel_share", 519740, 1014),
    ("filled/channel_subtract", 520754, 1506),
    ("filled/chart_multiple", 522260, 1254),
    ("filled/chart_person", 523514, 1315),
    ("filled/chat", 524829, 890),
    ("filled/chat_add", 525719, 739),
    ("filled/chat_arrow_back_down", 526458, 1160),
    ("filled/chat_bubbles_question", 527618, 2249),
    ("filled/chat_checkmark", 529867, 781),
    ("filled/chat_cursor", 530648, 741),
    ("filled/chat_dismiss", 531389, 929),
    ("filled/chat_empty", 532318, 418),
    ("filled/chat_help", 532736, 1082),
    ("filled/chat_hint_half", 533818, 2613),
    ("filled/chat_history", 536431, 1697),
    ("filled/chat_lock", 538128, 1061),
    ("filled/chat_multiple", 539189, 1273),
    ("filled/chat_multiple_checkmark", 540462, 1637),
    ("filled/chat_multiple_heart", 542099, 1583),
    ("filled/chat_multiple_minus", 543682, 1442),
    ("filled/chat_multiple_person", 545124, 1465),
    ("filled/chat_off", 546589, 1288),
    ("filled/chat_settings", 547877, 1590),
    ("filled/chat_sparkle", 549467, 3871),
    ("filled/chat_video", 553338, 675),
    ("filled/chat_warning", 554013, 818),
    ("filled/check", 554831, 972),
    ("filled/checkbox_1", 555803, 1154),
    ("filled/checkbox_2", 556957, 1722),
    ("filled/checkbox_arrow_right", 558679, 1177),
    ("filled/checkbox_checked", 559856, 593),
    ("filled/checkbox_indeterminate", 560449, 589),
    ("filled/checkbox_person", 561038, 1038),
    ("filled/checkbox_unchecked", 562076, 426),
    ("filled/checkbox_warning", 562502, 1293),
    ("filled/checkmark", 563795, 447),
    ("filled/checkmark_circle", 564242, 565),
    ("filled/checkmark_circle_hint", 564807, 3197),
    ("filled/checkmark_circle_sparkle", 568004, 3718),
    ("filled/checkmark_circle_square", 571722, 1236),
    ("filled/checkmark_circle_warning", 572958, 1329),
    ("filled/checkmark_lock", 574287, 1407),
    ("filled/checkmark_square", 575694, 599),
    ("filled/checkmark_starburst", 576293, 1846),
    ("filled/checkmark_underline_circle", 578139, 759),
    ("filled/chess", 578898, 1357),
    ("filled/chevron_circle_down", 580255, 562),
    ("filled/chevron_circle_left", 580817, 563),
    ("filled/chevron_circle_right", 581380, 562),
    ("filled/chevron_circle_up", 581942, 563),
    ("filled/chevron_down", 582505, 450),
    ("filled/chevron_down_up", 582955, 766),
    ("filled/chevron_left", 583721, 450),
    ("filled/chevron_right", 584171, 450),
    ("filled/chevron_up", 584621, 450),
    ("filled/chevron_up_down", 585071, 858),
    ("filled/circle", 585929, 246),
    ("filled/circle_edit", 586175, 859),
    ("filled/circle_half_fill", 587034, 306),
    ("filled/circle_highlight", 587340, 1483),
    ("filled/circle_hint", 588823, 2841),
    ("filled/circle_hint_cursor", 591664, 2822),
    ("filled/circle_hint_dismiss", 594486, 3013),
    ("filled/circle_hint_half_vertical", 597499, 2086),
    ("filled/circle_image", 599585, 850),
    ("filled/circle_line", 600435, 335),
    ("filled/circle_multiple_concentric", 600770, 582),
    ("filled/circle_multiple_concentric_dashes", 601352, 2871),
    ("filled/circle_multiple_hint_checkmark", 604223, 2273),
    ("filled/circle_off", 606496, 613),
    ("filled/circle_shadow", 607109, 1482),
    ("filled/circle_small", 608591, 246),
    ("filled/circle_sparkle", 608837, 3413),
    ("filled/city", 612250, 959),
    ("filled/class", 613209, 659),
    ("filled/classification", 613868, 1347),
    ("filled/clear_formatting", 615215, 1832),
    ("filled/clipboard", 617047, 520),
    ("filled/clipboard_3_day", 617567, 988),
    ("filled/clipboard_arrow_right", 618555, 1119),
    ("filled/clipboard_brush", 619674, 2280),
    ("filled/clipboard_chat_empty", 621954, 957),
    ("filled/clipboard_checkmark", 622911, 1056),
    ("filled/clipboard_clock", 623967, 969),
    ("filled/clipboard_code", 624936, 2019),
    ("filled/clipboard_data_bar", 626955, 981),
    ("filled/clipboard_day", 627936, 1003),
    ("filled/clipboard_error", 628939, 1058),
    ("filled/clipboard_heart", 629997, 1016),
    ("filled/clipboard_image", 631013, 1078),
    ("filled/clipboard_letter", 632091, 1241),
    ("filled/clipboard_link", 633332, 1485),
    ("filled/clipboard_markdown", 634817, 1717),
    ("filled/clipboard_math_formula", 636534, 1996),
    ("filled/clipboard_month", 638530, 1257),
    ("filled/clipboard_more", 639787, 1078),
    ("filled/clipboard_number_123", 640865, 3238),
    ("filled/clipboard_off", 644103, 886),
    ("filled/clipboard_paste", 644989, 1368),
    ("filled/clipboard_pulse", 646357, 1708),
    ("filled/clipboard_search", 648065, 1117),
    ("filled/clipboard_settings", 649182, 1635),
    ("filled/clipboard_task", 650817, 851),
    ("filled/clipboard_task_add", 651668, 1517),
    ("filled/clipboard_task_list_ltr", 653185, 1526),
    ("filled/clipboard_task_list_rtl", 654711, 1508),
    ("filled/clipboard_text_edit", 656219, 1423),
    ("filled/clipboard_text_ltr", 657642, 1034),
    ("filled/clipboard_text_rtl", 658676, 1054),
    ("filled/clock", 659730, 417),
    ("filled/clock_alarm", 660147, 1465),
    ("filled/clock_arrow_download", 661612, 1155),
    ("filled/clock_bill", 662767, 1105),
    ("filled/clock_dismiss", 663872, 1212),
    ("filled/clock_lock", 665084, 1031),
    ("filled/clock_pause", 666115, 969),
    ("filled/clock_sparkle", 667084, 3977),
    ("filled/clock_toolbox", 671061, 1278),
    ("filled/clock_warning", 672339, 1213),
    ("filled/closed_caption", 673552, 1049),
    ("filled/closed_caption_off", 674601, 1147),
    ("filled/clothes_hanger", 675748, 1213),
    ("filled/cloud", 676961, 363),
    ("filled/cloud_add", 677324, 1027),
    ("filled/cloud_archive", 678351, 766),
    ("filled/cloud_arrow_down", 679117, 986),
    ("filled/cloud_arrow_right", 680103, 975),
    ("filled/cloud_arrow_up", 681078, 986),
    ("filled/cloud_beaker", 682064, 908),
    ("filled/cloud_bidirectional", 682972, 1273),
    ("filled/cloud_checkmark", 684245, 923),
    ("filled/cloud_cube", 685168, 1125),
    ("filled/cloud_desktop", 686293, 813),
    ("filled/cloud_dismiss", 687106, 1122),
    ("filled/cloud_edit", 688228, 769),
    ("filled/cloud_error", 688997, 925),
    ("filled/cloud_flow", 689922, 1324),
    ("filled/cloud_link", 691246, 1425),
    ("filled/cloud_off", 692671, 720),
    ("filled/cloud_swap", 693391, 1274),
    ("filled/cloud_sync", 694665, 1462),
    ("filled/cloud_words", 696127, 816),
    ("filled/clover", 696943, 742),
    ("filled/code", 697685, 1007),
    ("filled/code_block", 698692, 912),
    ("filled/code_block_edit", 699604, 1297),
    ("filled/code_circle", 700901, 1173),
    ("filled/code_off", 702074, 1192),
    ("filled/coin_multiple", 703266, 680),
    ("filled/coin_stack", 703946, 680),
    ("filled/collections", 704626, 1518),
    ("filled/collections_add", 706144, 1833),
    ("filled/collections_empty", 707977, 982),
    ("filled/color", 708959, 1655),
    ("filled/color_background", 710614, 2548),
    ("filled/color_fill", 713162, 2112),
    ("filled/color_line", 715274, 821),
    ("filled/color_off", 716095, 2027),
    ("filled/column", 718122, 892),
    ("filled/column_edit", 719014, 1166),
    ("filled/column_triple", 720180, 559),
    ("filled/column_triple_edit", 720739, 917),
    ("filled/comma", 721656, 559),
    ("filled/comment", 722215, 327),
    ("filled/comment_add", 722542, 997),
    ("filled/comment_arrow_left", 723539, 900),
    ("filled/comment_arrow_right", 724439, 903),
    ("filled/comment_badge", 725342, 515),
    ("filled/comment_checkmark", 725857, 842),
    ("filled/comment_dismiss", 726699, 1039),
    ("filled/comment_edit", 727738, 741),
    ("filled/comment_error", 728479, 828),
    ("filled/comment_lightning", 729307, 726),
    ("filled/comment_link", 730033, 1342),
    ("filled/comment_mention", 731375, 1650),
    ("filled/comment_multiple", 733025, 603),
    ("filled/comment_multiple_checkmark", 733628, 1090),
    ("filled/comment_multiple_link", 734718, 1665),
    ("filled/comment_note", 736383, 749),
    ("filled/comment_off", 737132, 613),
    ("filled/comment_quote", 737745, 1801),
    ("filled/comment_text", 739546, 934),
    ("filled/communication", 740480, 1143),
    ("filled/communication_person", 741623, 1262),
    ("filled/communication_shield", 742885, 1439),
    ("filled/compass_northwest", 744324, 519),
    ("filled/compass_true_north", 744843, 1089),
    ("filled/component_2_double_tap_swipe_down", 745932, 1344),
    ("filled/component_2_double_tap_swipe_up", 747276, 1349),
    ("filled/compose", 748625, 752),
    ("filled/conference_room", 749377, 668),
    ("filled/conference_room_sparkle", 750045, 3493),
    ("filled/connected", 753538, 1168),
    ("filled/connector", 754706, 1350),
    ("filled/contact_card", 756056, 1298),
    ("filled/contact_card_generic", 757354, 852),
    ("filled/contact_card_group", 758206, 1781),
    ("filled/contact_card_ribbon", 759987, 1610),
    ("filled/content_settings", 761597, 2076),
    ("filled/content_view", 763673, 1220),
    ("filled/content_view_gallery", 764893, 818),
    ("filled/content_view_gallery_lightning", 765711, 1166),
    ("filled/contract_down_left", 766877, 875),
    ("filled/contract_up_right", 767752, 822),
    ("filled/control_button", 768574, 1345),
    ("filled/convert_range", 769919, 1419),
    ("filled/cookies", 771338, 1100),
    ("filled/copy", 772438, 453),
    ("filled/copy_add", 772891, 1083),
    ("filled/copy_arrow_right", 773974, 1064),
    ("filled/copy_select", 775038, 1780),
    ("filled/couch", 776818, 713),
    ("filled/counter", 777531, 1362),
    ("filled/cowork", 778893, 2286),
    ("filled/credit_card_clock", 781179, 642),
    ("filled/credit_card_person", 781821, 666),
    ("filled/credit_card_toolbox", 782487, 1003),
    ("filled/crop", 783490, 683),
    ("filled/crop_arrow_rotate", 784173, 1429),
    ("filled/crop_interim", 785602, 1581),
    ("filled/crop_interim_off", 787183, 1939),
    ("filled/crop_sparkle", 789122, 3405),
    ("filled/crown", 792527, 906),
    ("filled/crown_subtract", 793433, 1129),
    ("filled/cube", 794562, 845),
    ("filled/cube_checkmark", 795407, 1282),
    ("filled/cube_multiple", 796689, 1324),
    ("filled/cube_quick", 798013, 1389),
    ("filled/cube_sync", 799402, 2001),
    ("filled/cube_tree", 801403, 1221),
    ("filled/currency_dollar_euro", 802624, 2410),
    ("filled/currency_dollar_rupee", 805034, 1734),
    ("filled/cursor", 806768, 376),
    ("filled/cursor_click", 807144, 1143),
    ("filled/cursor_hover", 808287, 766),
    ("filled/cursor_hover_off", 809053, 765),
    ("filled/cut", 809818, 1223),
    ("filled/dark_theme", 811041, 311),
    ("filled/data_area", 811352, 546),
    ("filled/data_bar_horizontal", 811898, 708),
    ("filled/data_bar_vertical", 812606, 660),
    ("filled/data_bar_vertical_add", 813266, 1305),
    ("filled/data_bar_vertical_arrow_down", 814571, 1276),
    ("filled/data_bar_vertical_ascending", 815847, 685),
    ("filled/data_bar_vertical_edit", 816532, 1022),
    ("filled/data_bar_vertical_star", 817554, 1294),
    ("filled/data_funnel", 818848, 708),
    ("filled/data_histogram", 819556, 388),
    ("filled/data_line", 819944, 710),
    ("filled/data_pie", 820654, 792),
    ("filled/data_scatter", 821446, 649),
    ("filled/data_sunburst", 822095, 2730),
    ("filled/data_treemap", 824825, 324),
    ("filled/data_trending", 825149, 863),
    ("filled/data_usage", 826012, 933),
    ("filled/data_usage_checkmark", 826945, 1429),
    ("filled/data_usage_edit", 828374, 1292),
    ("filled/data_usage_settings", 829666, 2008),
    ("filled/data_usage_sparkle", 831674, 4185),
    ("filled/data_usage_toolbox", 835859, 1837),
    ("filled/data_waterfall", 837696, 442),
    ("filled/data_whisker", 838138, 1098),
    ("filled/database", 839236, 500),
    ("filled/database_arrow_right", 839736, 1127),
    ("filled/database_checkmark", 840863, 1064),
    ("filled/database_link", 841927, 1589),
    ("filled/database_person", 843516, 989),
    ("filled/database_search", 844505, 1182),
    ("filled/database_settings", 845687, 1552),
    ("filled/database_switch", 847239, 1517),
    ("filled/decimal_arrow_left", 848756, 1337),
    ("filled/decimal_arrow_right", 850093, 1343),
    ("filled/delete", 851436, 806),
    ("filled/delete_dismiss", 852242, 1228),
    ("filled/delete_off", 853470, 1077),
    ("filled/dentist", 854547, 1947),
    ("filled/design_ideas", 856494, 2032),
    ("filled/desk", 858526, 511),
    ("filled/desk_checkmark", 859037, 1107),
    ("filled/desk_multiple", 860144, 768),
    ("filled/desk_multiple_checkmark", 860912, 1314),
    ("filled/desk_sparkle", 862226, 3390),
    ("filled/desktop", 865616, 705),
    ("filled/desktop_arrow_down", 866321, 1242),
    ("filled/desktop_arrow_down_off", 867563, 1563),
    ("filled/desktop_arrow_right", 869126, 1247),
    ("filled/desktop_checkmark", 870373, 1185),
    ("filled/desktop_cursor", 871558, 1038),
    ("filled/desktop_edit", 872596, 1174),
    ("filled/desktop_flow", 873770, 1687),
    ("filled/desktop_keyboard", 875457, 1767),
    ("filled/desktop_mac", 877224, 712),
    ("filled/desktop_off", 877936, 952),
    ("filled/desktop_pulse", 878888, 1938),
    ("filled/desktop_signal", 880826, 2610),
    ("filled/desktop_speaker", 883436, 2449),
    ("filled/desktop_speaker_off", 885885, 2695),
    ("filled/desktop_sync", 888580, 1690),
    ("filled/desktop_toolbox", 890270, 1537),
    ("filled/desktop_tower", 891807, 736),
    ("filled/developer_board", 892543, 2254),
    ("filled/developer_board_search", 894797, 2540),
    ("filled/device_eq", 897337, 924),
    ("filled/device_meeting_room", 898261, 545),
    ("filled/device_meeting_room_all_in_one", 898806, 453),
    ("filled/device_meeting_room_bar", 899259, 910),
    ("filled/device_meeting_room_remote", 900169, 1123),
    ("filled/diagram", 901292, 1087),
    ("filled/dialpad", 902379, 1999),
    ("filled/dialpad_off", 904378, 2073),
    ("filled/dialpad_question_mark", 906451, 2693),
    ("filled/diamond", 909144, 402),
    ("filled/diamond_dismiss", 909546, 925),
    ("filled/diamond_link", 910471, 1524),
    ("filled/directions", 911995, 943),
    ("filled/dishwasher", 912938, 1015),
    ("filled/dismiss", 913953, 727),
    ("filled/dismiss_circle", 914680, 1027),
    ("filled/dismiss_square", 915707, 789),
    ("filled/diversity", 916496, 963),
    ("filled/divider_short", 917459, 253),
    ("filled/divider_tall", 917712, 253),
    ("filled/dock", 917965, 928),
    ("filled/dock_row", 918893, 1287),
    ("filled/doctor", 920180, 461),
    ("filled/document", 920641, 319),
    ("filled/document_100", 920960, 1758),
    ("filled/document_add", 922718, 939),
    ("filled/document_arrow_down", 923657, 898),
    ("filled/document_arrow_down_off", 924555, 1264),
    ("filled/document_arrow_left", 925819, 901),
    ("filled/document_arrow_right", 926720, 956),
    ("filled/document_arrow_up", 927676, 902),
    ("filled/document_border", 928578, 567),
    ("filled/document_border_print", 929145, 1284),
    ("filled/document_briefcase", 930429, 823),
    ("filled/document_bullet_list", 931252, 1184),
    ("filled/document_bullet_list_arrow_left", 932436, 1268),
    ("filled/document_bullet_list_clock", 933704, 1662),
    ("filled/document_bullet_list_cube", 935366, 1505),
    ("filled/document_bullet_list_multiple", 936871, 1359),
    ("filled/document_bullet_list_off", 938230, 1606),
    ("filled/document_catch_up", 939836, 1677),
    ("filled/document_checkmark", 941513, 898),
    ("filled/document_chevron_double", 942411, 1158),
    ("filled/document_copy", 943569, 584),
    ("filled/document_css", 944153, 3815),
    ("filled/document_csv", 947968, 3194),
    ("filled/document_cube", 951162, 1141),
    ("filled/document_data", 952303, 767),
    ("filled/document_data_link", 953070, 1714),
    ("filled/document_data_lock", 954784, 1195),
    ("filled/document_database", 955979, 2109),
    ("filled/document_dismiss", 958088, 1041),
    ("filled/document_edit", 959129, 790),
    ("filled/document_endnote", 959919, 1114),
    ("filled/document_error", 961033, 825),
    ("filled/document_fit", 961858, 1106),
    ("filled/document_flowchart", 962964, 851),
    ("filled/document_folder", 963815, 682),
    ("filled/document_footer", 964497, 653),
    ("filled/document_footer_dismiss", 965150, 1420),
    ("filled/document_globe", 966570, 1604),
    ("filled/document_header", 968174, 603),
    ("filled/document_header_arrow_down", 968777, 1165),
    ("filled/document_header_dismiss", 969942, 1406),
    ("filled/document_header_footer", 971348, 832),
    ("filled/document_heart", 972180, 880),
    ("filled/document_heart_pulse", 973060, 1891),
    ("filled/document_javascript", 974951, 1491),
    ("filled/document_landscape", 976442, 337),
    ("filled/document_landscape_data", 976779, 640),
    ("filled/document_landscape_split", 977419, 352),
    ("filled/document_landscape_split_hint", 977771, 1299),
    ("filled/document_lightning", 979070, 762),
    ("filled/document_link", 979832, 1239),
    ("filled/document_lock", 981071, 858),
    ("filled/document_margins", 981929, 879),
    ("filled/document_mention", 982808, 1495),
    ("filled/document_multiple", 984303, 799),
    ("filled/document_multiple_percent", 985102, 1559),
    ("filled/document_multiple_prohibited", 986661, 1058),
    ("filled/document_one_page", 987719, 709),
    ("filled/document_one_page_add", 988428, 1200),
    ("filled/document_one_page_columns", 989628, 563),
    ("filled/document_one_page_link", 990191, 1615),
    ("filled/document_one_page_multiple", 991806, 1044),
    ("filled/document_one_page_multiple_sparkle", 992850, 3931),
    ("filled/document_one_page_sparkle", 996781, 3761),
    ("filled/document_page_bottom_center", 1000542, 1398),
    ("filled/document_page_bottom_left", 1001940, 1397),
    ("filled/document_page_bottom_right", 1003337, 1409),
    ("filled/document_page_break", 1004746, 1193),
    ("filled/document_page_number", 1005939, 1380),
    ("filled/document_page_top_center", 1007319, 1395),
    ("filled/document_page_top_left", 1008714, 1394),
    ("filled/document_page_top_right", 1010108, 1406),
    ("filled/document_pdf", 1011514, 1485),
    ("filled/document_percent", 1012999, 1309),
    ("filled/document_pill", 1014308, 1083),
    ("filled/document_print", 1015391, 1069),
    ("filled/document_prohibited", 1016460, 807),
    ("filled/document_question_mark", 1017267, 1140),
    ("filled/document_queue", 1018407, 1125),
    ("filled/document_queue_add", 1019532, 1663),
    ("filled/document_queue_multiple", 1021195, 1405),
    ("filled/document_ribbon", 1022600, 843),
    ("filled/document_save", 1023443, 821),
    ("filled/document_search", 1024264, 906),
    ("filled/document_signature", 1025170, 1036),
    ("filled/document_sparkle", 1026206, 3615),
    ("filled/document_split_hint", 1029821, 1254),
    ("filled/document_split_hint_off", 1031075, 2053),
    ("filled/document_square", 1033128, 443),
    ("filled/document_sync", 1033571, 1364),
    ("filled/document_table", 1034935, 725),
    ("filled/document_table_arrow_right", 1035660, 1209),
    ("filled/document_table_checkmark", 1036869, 1151),
    ("filled/document_table_cube", 1038020, 1525),
    ("filled/document_table_search", 1039545, 1153),
    ("filled/document_table_truck", 1040698, 1787),
    ("filled/document_target", 1042485, 1423),
    ("filled/document_text", 1043908, 802),
    ("filled/document_text_clock", 1044710, 1049),
    ("filled/document_text_extract", 1045759, 880),
    ("filled/document_text_link", 1046639, 1773),
    ("filled/document_text_toolbox", 1048412, 1444),
    ("filled/document_toolbox", 1049856, 1006),
    ("filled/document_width", 1050862, 2336),
    ("filled/document_word", 1053198, 666),
    ("filled/door", 1053864, 427),
    ("filled/door_add", 1054291, 1033),
    ("filled/door_arrow_left", 1055324, 1042),
    ("filled/door_tag", 1056366, 641),
    ("filled/double_swipe_down", 1057007, 1547),
    ("filled/double_swipe_up", 1058554, 1522),
    ("filled/double_tap_swipe_down", 1060076, 1126),
    ("filled/double_tap_swipe_up", 1061202, 1214),
    ("filled/drafts", 1062416, 1026),
    ("filled/drag", 1063442, 3134),
    ("filled/draw_image", 1066576, 2215),
    ("filled/draw_shape", 1068791, 1706),
    ("filled/draw_text", 1070497, 1369),
    ("filled/drawer", 1071866, 900),
    ("filled/drawer_add", 1072766, 1201),
    ("filled/drawer_arrow_download", 1073967, 1355),
    ("filled/drawer_dismiss", 1075322, 1243),
    ("filled/drawer_play", 1076565, 905),
    ("filled/drawer_subtract", 1077470, 953),
    ("filled/drink_beer", 1078423, 1006),
    ("filled/drink_coffee", 1079429, 1446),
    ("filled/drink_margarita", 1080875, 917),
    ("filled/drink_to_go", 1081792, 663),
    ("filled/drink_wine", 1082455, 1154),
    ("filled/drive_train", 1083609, 1012),
    ("filled/drop", 1084621, 525),
    ("filled/dual_screen", 1085146, 1148),
    ("filled/dual_screen_add", 1086294, 1997),
    ("filled/dual_screen_arrow_right", 1088291, 1966),
    ("filled/dual_screen_arrow_up", 1090257, 1656),
    ("filled/dual_screen_clock", 1091913, 1527),
    ("filled/dual_screen_closed_alert", 1093440, 1140),
    ("filled/dual_screen_desktop", 1094580, 1334),
    ("filled/dual_screen_dismiss", 1095914, 2073),
    ("filled/dual_screen_group", 1097987, 622),
    ("filled/dual_screen_header", 1098609, 749),
    ("filled/dual_screen_lock", 1099358, 1664),
    ("filled/dual_screen_mirror", 1101022, 1304),
    ("filled/dual_screen_pagination", 1102326, 1228),
    ("filled/dual_screen_settings", 1103554, 2269),
    ("filled/dual_screen_span", 1105823, 1286),
    ("filled/dual_screen_speaker", 1107109, 3155),
    ("filled/dual_screen_status_bar", 1110264, 858),
    ("filled/dual_screen_tablet", 1111122, 1275),
    ("filled/dual_screen_update", 1112397, 1362),
    ("filled/dual_screen_vertical_scroll", 1113759, 1378),
    ("filled/dual_screen_vibrate", 1115137, 2183),
    ("filled/dumbbell", 1117320, 1809),
    ("filled/dust", 1119129, 836),
    ("filled/earth", 1119965, 2598),
    ("filled/earth_leaf", 1122563, 3091),
    ("filled/edit", 1125654, 576),
    ("filled/edit_arrow_back", 1126230, 1288),
    ("filled/edit_line_horizontal_3", 1127518, 848),
    ("filled/edit_lock", 1128366, 1128),
    ("filled/edit_off", 1129494, 874),
    ("filled/edit_person", 1130368, 986),
    ("filled/edit_prohibited", 1131354, 1239),
    ("filled/edit_settings", 1132593, 1794),
    ("filled/elevator", 1134387, 1109),
    ("filled/emoji", 1135496, 1142),
    ("filled/emoji_add", 1136638, 2047),
    ("filled/emoji_angry", 1138685, 1591),
    ("filled/emoji_edit", 1140276, 1583),
    ("filled/emoji_hand", 1141859, 2281),
    ("filled/emoji_hint", 1144140, 3393),
    ("filled/emoji_laugh", 1147533, 1078),
    ("filled/emoji_meh", 1148611, 824),
    ("filled/emoji_meme", 1149435, 968),
    ("filled/emoji_multiple", 1150403, 1976),
    ("filled/emoji_sad", 1152379, 1158),
    ("filled/emoji_sad_slight", 1153537, 1131),
    ("filled/emoji_smile_slight", 1154668, 1125),
    ("filled/emoji_sparkle", 1155793, 5443),
    ("filled/emoji_surprise", 1161236, 886),
    ("filled/engine", 1162122, 1056),
    ("filled/equal_circle", 1163178, 630),
    ("filled/equal_off", 1163808, 686),
    ("filled/eraser", 1164494, 721),
    ("filled/eraser_medium", 1165215, 981),
    ("filled/eraser_segment", 1166196, 825),
    ("filled/eraser_small", 1167021, 883),
    ("filled/eraser_tool", 1167904, 375),
    ("filled/error_circle", 1168279, 678),
    ("filled/error_circle_hint", 1168957, 3117),
    ("filled/expand_up_left", 1172074, 911),
    ("filled/expand_up_right", 1172985, 871),
    ("filled/extended_dock", 1173856, 1114),
    ("filled/eye", 1174970, 704),
    ("filled/eye_circle", 1175674, 1751),
    ("filled/eye_lines", 1177425, 1411),
    ("filled/eye_off", 1178836, 1165),
    ("filled/eye_tracking", 1180001, 3054),
    ("filled/eye_tracking_off", 1183055, 3509),
    ("filled/eyedropper", 1186564, 1268),
    ("filled/eyedropper_off", 1187832, 1516),
    ("filled/f_stop", 1189348, 858),
    ("filled/fast_acceleration", 1190206, 1924),
    ("filled/fast_forward", 1192130, 534),
    ("filled/feed", 1192664, 1146),
    ("filled/filmstrip", 1193810, 1147),
    ("filled/filmstrip_arrow_up", 1194957, 1425),
    ("filled/filmstrip_globe", 1196382, 2089),
    ("filled/filmstrip_image", 1198471, 1399),
    ("filled/filmstrip_play", 1199870, 1322),
    ("filled/filmstrip_split", 1201192, 1329),
    ("filled/filter", 1202521, 626),
    ("filled/filter_add", 1203147, 1130),
    ("filled/filter_dismiss", 1204277, 1320),
    ("filled/filter_sync", 1205597, 1546),
    ("filled/fingerprint", 1207143, 3909),
    ("filled/fire", 1211052, 1221),
    ("filled/fireplace", 1212273, 1324),
    ("filled/fixed_width", 1213597, 789),
    ("filled/flag", 1214386, 456),
    ("filled/flag_clock", 1214842, 796),
    ("filled/flag_off", 1215638, 739),
    ("filled/flag_pride", 1216377, 632),
    ("filled/flag_pride_intersex_inclusive_progress", 1217009, 1399),
    ("filled/flag_pride_philadelphia", 1218408, 777),
    ("filled/flag_pride_progress", 1219185, 1053),
    ("filled/flash", 1220238, 452),
    ("filled/flash_auto", 1220690, 1059),
    ("filled/flash_checkmark", 1221749, 1023),
    ("filled/flash_flow", 1222772, 2262),
    ("filled/flash_off", 1225034, 753),
    ("filled/flash_settings", 1225787, 1649),
    ("filled/flash_sparkle", 1227436, 3669),
    ("filled/flashlight", 1231105, 1363),
    ("filled/flashlight_off", 1232468, 942),
    ("filled/flip_horizontal", 1233410, 677),
    ("filled/flip_vertical", 1234087, 669),
    ("filled/flow", 1234756, 589),
    ("filled/flow_arrow", 1235345, 851),
    ("filled/flow_dot", 1236196, 671),
    ("filled/flow_sparkle", 1236867, 2569),
    ("filled/flowchart", 1239436, 994),
    ("filled/flowchart_circle", 1240430, 778),
    ("filled/fluent", 1241208, 631),
    ("filled/fluid", 1241839, 652),
    ("filled/folder", 1242491, 472),
    ("filled/folder_add", 1242963, 1096),
    ("filled/folder_arrow_left", 1244059, 1055),
    ("filled/folder_arrow_right", 1245114, 1055),
    ("filled/folder_arrow_up", 1246169, 1055),
    ("filled/folder_dismiss", 1247224, 1212),
    ("filled/folder_document", 1248436, 746),
    ("filled/folder_globe", 1249182, 1750),
    ("filled/folder_lightning", 1250932, 861),
    ("filled/folder_link", 1251793, 1525),
    ("filled/folder_mail", 1253318, 830),
    ("filled/folder_multiple", 1254148, 890),
    ("filled/folder_open", 1255038, 619),
    ("filled/folder_open_down", 1255657, 635),
    ("filled/folder_open_vertical", 1256292, 657),
    ("filled/folder_people", 1256949, 1321),
    ("filled/folder_person", 1258270, 912),
    ("filled/folder_prohibited", 1259182, 964),
    ("filled/folder_search", 1260146, 1059),
    ("filled/folder_swap", 1261205, 1359),
    ("filled/folder_sync", 1262564, 1529),
    ("filled/folder_zip", 1264093, 1146),
    ("filled/font_decrease", 1265239, 859),
    ("filled/font_increase", 1266098, 876),
    ("filled/font_space_tracking_in", 1266974, 2091),
    ("filled/font_space_tracking_out", 1269065, 1839),
    ("filled/food", 1270904, 1354),
    ("filled/food_apple", 1272258, 1545),
    ("filled/food_cake", 1273803, 922),
    ("filled/food_carrot", 1274725, 634),
    ("filled/food_chicken_leg", 1275359, 1172),
    ("filled/food_egg", 1276531, 1003),
    ("filled/food_fish", 1277534, 1403),
    ("filled/food_grains", 1278937, 1581),
    ("filled/food_pizza", 1280518, 1567),
    ("filled/food_toast", 1282085, 910),
    ("filled/form", 1282995, 1276),
    ("filled/form_multiple", 1284271, 1174),
    ("filled/form_multiple_collection", 1285445, 1521),
    ("filled/form_new", 1286966, 1759),
    ("filled/fps_120", 1288725, 3405),
    ("filled/fps_240", 1292130, 3581),
    ("filled/fps_30", 1295711, 2832),
    ("filled/fps_60", 1298543, 2739),
    ("filled/fps_960", 1301282, 3272),
    ("filled/frame", 1304554, 720),
    ("filled/full_screen_maximize", 1305274, 822),
    ("filled/full_screen_minimize", 1306096, 854),
    ("filled/games", 1306950, 1127),
    ("filled/gantt_chart", 1308077, 979),
    ("filled/gas", 1309056, 1174),
    ("filled/gas_pump", 1310230, 1022),
    ("filled/gauge", 1311252, 1659),
    ("filled/gauge_rotate_0", 1312911, 706),
    ("filled/gauge_rotate_315", 1313617, 1066),
    ("filled/gavel", 1314683, 1224),
    ("filled/gesture", 1315907, 738),
    ("filled/gif", 1316645, 2089),
    ("filled/gift", 1318734, 950),
    ("filled/gift_card", 1319684, 1017),
    ("filled/gift_card_add", 1320701, 1643),
    ("filled/gift_card_arrow_right", 1322344, 1602),
    ("filled/gift_card_money", 1323946, 1683),
    ("filled/gift_card_multiple", 1325629, 1252),
    ("filled/gift_open", 1326881, 1774),
    ("filled/glance", 1328655, 1010),
    ("filled/glance_horizontal", 1329665, 1106),
    ("filled/glance_horizontal_sparkles", 1330771, 3404),
    ("filled/glasses", 1334175, 1171),
    ("filled/glasses_off", 1335346, 1243),
    ("filled/globe", 1336589, 1892),
    ("filled/globe_add", 1338481, 2508),
    ("filled/globe_arrow_forward", 1340989, 2342),
    ("filled/globe_arrow_up", 1343331, 2130),
    ("filled/globe_clock", 1345461, 1952),
    ("filled/globe_desktop", 1347413, 1759),
    ("filled/globe_error", 1349172, 2069),
    ("filled/globe_location", 1351241, 2109),
    ("filled/globe_off", 1353350, 2172),
    ("filled/globe_person", 1355522, 2088),
    ("filled/globe_prohibited", 1357610, 2039),
    ("filled/globe_search", 1359649, 2008),
    ("filled/globe_shield", 1361657, 2018),
    ("filled/globe_surface", 1363675, 2605),
    ("filled/globe_sync", 1366280, 2604),
    ("filled/globe_video", 1368884, 1973),
    ("filled/globe_warning", 1370857, 2198),
    ("filled/grid", 1373055, 734),
    ("filled/grid_circles", 1373789, 589),
    ("filled/grid_dots", 1374378, 1151),
    ("filled/group", 1375529, 1326),
    ("filled/group_dismiss", 1376855, 1612),
    ("filled/group_list", 1378467, 1430),
    ("filled/group_return", 1379897, 1553),
    ("filled/guardian", 1381450, 1216),
    ("filled/guest", 1382666, 892),
    ("filled/guest_add", 1383558, 1331),
    ("filled/guitar", 1384889, 1074),
    ("filled/hand_draw", 1385963, 2389),
    ("filled/hand_left", 1388352, 1157),
    ("filled/hand_left_chat", 1389509, 2118),
    ("filled/hand_multiple", 1391627, 3776),
    ("filled/hand_multiple_stack", 1395403, 3280),
    ("filled/hand_point", 1398683, 579),
    ("filled/hand_right", 1399262, 1196),
    ("filled/hand_right_off", 1400458, 1327),
    ("filled/hand_wave", 1401785, 2029),
    ("filled/handshake", 1403814, 3866),
    ("filled/haptic_strong", 1407680, 1620),
    ("filled/haptic_weak", 1409300, 1465),
    ("filled/hard_drive", 1410765, 657),
    ("filled/hard_drive_call", 1411422, 1180),
    ("filled/hat_graduation", 1412602, 1413),
    ("filled/hat_graduation_add", 1414015, 1919),
    ("filled/hat_graduation_sparkle", 1415934, 4366),
    ("filled/hd", 1420300, 825),
    ("filled/hd_off", 1421125, 1307),
    ("filled/hdr", 1422432, 2189),
    ("filled/hdr_off", 1424621, 2132),
    ("filled/headphones", 1426753, 447),
    ("filled/headphones_sound_wave", 1427200, 979),
    ("filled/headset", 1428179, 744),
    ("filled/headset_add", 1428923, 1429),
    ("filled/headset_vr", 1430352, 1067),
    ("filled/headset_vr_off", 1431419, 1321),
    ("filled/heart", 1432740, 450),
    ("filled/heart_broken", 1433190, 786),
    ("filled/heart_circle", 1433976, 563),
    ("filled/heart_circle_hint", 1434539, 3127),
    ("filled/heart_off", 1437666, 787),
    ("filled/heart_pulse", 1438453, 1706),
    ("filled/hexagon", 1440159, 472),
    ("filled/hexagon_sparkle", 1440631, 3489),
    ("filled/hexagon_three", 1444120, 1151),
    ("filled/highlight", 1445271, 558),
    ("filled/highlight_accent", 1445829, 405),
    ("filled/highway", 1446234, 1124),
    ("filled/history", 1447358, 827),
    ("filled/history_dismiss", 1448185, 1586),
    ("filled/home", 1449771, 599),
    ("filled/home_add", 1450370, 1025),
    ("filled/home_checkmark", 1451395, 771),
    ("filled/home_database", 1452166, 1279),
    ("filled/home_empty", 1453445, 388),
    ("filled/home_garage", 1453833, 578),
    ("filled/home_heart", 1454411, 957),
    ("filled/home_money", 1455368, 1071),
    ("filled/home_more", 1456439, 1462),
    ("filled/home_person", 1457901, 981),
    ("filled/home_split", 1458882, 912),
    ("filled/hourglass", 1459794, 1148),
    ("filled/hourglass_half", 1460942, 700),
    ("filled/hourglass_one_quarter", 1461642, 510),
    ("filled/hourglass_three_quarter", 1462152, 886),
    ("filled/icons", 1463038, 1858),
    ("filled/image", 1464896, 783),
    ("filled/image_add", 1465679, 1439),
    ("filled/image_alt_text", 1467118, 1334),
    ("filled/image_arrow_back", 1468452, 1602),
    ("filled/image_arrow_counterclockwise", 1470054, 1731),
    ("filled/image_arrow_forward", 1471785, 1598),
    ("filled/image_border", 1473383, 763),
    ("filled/image_circle", 1474146, 671),
    ("filled/image_copy", 1474817, 1100),
    ("filled/image_edit", 1475917, 1437),
    ("filled/image_globe", 1477354, 2461),
    ("filled/image_multiple", 1479815, 1009),
    ("filled/image_off", 1480824, 980),
    ("filled/image_prohibited", 1481804, 1450),
    ("filled/image_reflection", 1483254, 1376),
    ("filled/image_search", 1484630, 1491),
    ("filled/image_shadow", 1486121, 946),
    ("filled/image_sparkle", 1487067, 4090),
    ("filled/image_split", 1491157, 1606),
    ("filled/image_table", 1492763, 737),
    ("filled/immersive_reader", 1493500, 2039),
    ("filled/important", 1495539, 622),
    ("filled/incognito", 1496161, 1278),
    ("filled/info", 1497439, 598),
    ("filled/info_sparkle", 1498037, 3741),
    ("filled/ink_stroke", 1501778, 2446),
    ("filled/ink_stroke_arrow_down", 1504224, 2703),
    ("filled/ink_stroke_arrow_up_down", 1506927, 2942),
    ("filled/inking_tool", 1509869, 983),
    ("filled/inking_tool_accent", 1510852, 546),
    ("filled/inprivate_account", 1511398, 915),
    ("filled/ios_arrow", 1512313, 448),
    ("filled/ios_arrow_ltr", 1512761, 448),
    ("filled/ios_arrow_rtl", 1513209, 449),
    ("filled/iot", 1513658, 1634),
    ("filled/iot_alert", 1515292, 1560),
    ("filled/item_compare", 1516852, 630),
    ("filled/javascript", 1517482, 980),
    ("filled/key", 1518462, 942),
    ("filled/key_command", 1519404, 895),
    ("filled/key_multiple", 1520299, 1112),
    ("filled/key_reset", 1521411, 2282),
    ("filled/keyboard", 1523693, 1913),
    ("filled/keyboard_123", 1525606, 5121),
    ("filled/keyboard_dock", 1530727, 2366),
    ("filled/keyboard_layout_float", 1533093, 2165),
    ("filled/keyboard_layout_one_handed_left", 1535258, 1064),
    ("filled/keyboard_layout_resize", 1536322, 2229),
    ("filled/keyboard_layout_split", 1538551, 1840),
    ("filled/keyboard_off", 1540391, 1964),
    ("filled/keyboard_shift", 1542355, 455),
    ("filled/keyboard_shift_uppercase", 1542810, 599),
    ("filled/keyboard_tab", 1543409, 789),
    ("filled/kiosk", 1544198, 457),
    ("filled/laptop", 1544655, 428),
    ("filled/laptop_briefcase", 1545083, 819),
    ("filled/laptop_multiple", 1545902, 684),
    ("filled/laptop_off", 1546586, 663),
    ("filled/laptop_person", 1547249, 807),
    ("filled/laptop_settings", 1548056, 1535),
    ("filled/lasso", 1549591, 3546),
    ("filled/launcher_settings", 1553137, 2434),
    ("filled/layer", 1555571, 1169),
    ("filled/layer_diagonal", 1556740, 802),
    ("filled/layer_diagonal_add", 1557542, 1416),
    ("filled/layer_diagonal_person", 1558958, 1241),
    ("filled/layer_diagonal_sparkle", 1560199, 3806),
    ("filled/layout_add_above", 1564005, 419),
    ("filled/layout_add_below", 1564424, 430),
    ("filled/layout_cell_four", 1564854, 372),
    ("filled/layout_cell_four_focus_bottom_left", 1565226, 483),
    ("filled/layout_cell_four_focus_bottom_right", 1565709, 478),
    ("filled/layout_cell_four_focus_top_left", 1566187, 488),
    ("filled/layout_cell_four_focus_top_right", 1566675, 481),
    ("filled/layout_column_four", 1567156, 342),
    ("filled/layout_column_four_focus_center_left", 1567498, 501),
    ("filled/layout_column_four_focus_center_right", 1567999, 500),
    ("filled/layout_column_four_focus_left", 1568499, 433),
    ("filled/layout_column_four_focus_right", 1568932, 422),
    ("filled/layout_column_one_third_left", 1569354, 296),
    ("filled/layout_column_one_third_right", 1569650, 300),
    ("filled/layout_column_one_third_right_hint", 1569950, 1082),
    ("filled/layout_column_three", 1571032, 319),
    ("filled/layout_column_three_focus_center", 1571351, 471),
    ("filled/layout_column_three_focus_left", 1571822, 406),
    ("filled/layout_column_three_focus_right", 1572228, 399),
    ("filled/layout_column_two", 1572627, 308),
    ("filled/layout_column_two_edit", 1572935, 674),
    ("filled/layout_column_two_focus_left", 1573609, 379),
    ("filled/layout_column_two_focus_right", 1573988, 373),
    ("filled/layout_column_two_split_left", 1574361, 336),
    ("filled/layout_column_two_split_left_focus_bottom_left", 1574697, 443),
    ("filled/layout_column_two_split_left_focus_right", 1575140, 401),
    ("filled/layout_column_two_split_left_focus_top_left", 1575541, 449),
    ("filled/layout_column_two_split_right", 1575990, 338),
    ("filled/layout_column_two_split_right_focus_bottom_right", 1576328, 439),
    ("filled/layout_column_two_split_right_focus_left", 1576767, 408),
    ("filled/layout_column_two_split_right_focus_top_right", 1577175, 445),
    ("filled/layout_dynamic", 1577620, 347),
    ("filled/layout_infographic", 1577967, 994),
    ("filled/layout_row_four", 1578961, 340),
    ("filled/layout_row_four_focus_bottom", 1579301, 424),
    ("filled/layout_row_four_focus_center_bottom", 1579725, 503),
    ("filled/layout_row_four_focus_center_top", 1580228, 503),
    ("filled/layout_row_four_focus_top", 1580731, 431),
    ("filled/layout_row_three", 1581162, 320),
    ("filled/layout_row_three_focus_bottom", 1581482, 399),
    ("filled/layout_row_three_focus_center", 1581881, 472),
    ("filled/layout_row_three_focus_top", 1582353, 406),
    ("filled/layout_row_two", 1582759, 306),
    ("filled/layout_row_two_focus_bottom", 1583065, 373),
    ("filled/layout_row_two_focus_top", 1583438, 378),
    ("filled/layout_row_two_settings", 1583816, 1503),
    ("filled/layout_row_two_split_bottom", 1585319, 341),
    ("filled/layout_row_two_split_bottom_focus_bottom_left", 1585660, 443),
    ("filled/layout_row_two_split_bottom_focus_bottom_right", 1586103, 440),
    ("filled/layout_row_two_split_bottom_focus_top", 1586543, 409),
    ("filled/layout_row_two_split_top", 1586952, 345),
    ("filled/layout_row_two_split_top_focus_bottom", 1587297, 403),
    ("filled/layout_row_two_split_top_focus_top_left", 1587700, 449),
    ("filled/layout_row_two_split_top_focus_top_right", 1588149, 443),
    ("filled/leaf_one", 1588592, 871),
    ("filled/leaf_three", 1589463, 1276),
    ("filled/leaf_two", 1590739, 1092),
    ("filled/learning_app", 1591831, 1384),
    ("filled/library", 1593215, 625),
    ("filled/lightbulb", 1593840, 635),
    ("filled/lightbulb_checkmark", 1594475, 1182),
    ("filled/lightbulb_circle", 1595657, 783),
    ("filled/lightbulb_filament", 1596440, 1418),
    ("filled/lightbulb_person", 1597858, 1116),
    ("filled/lightbulb_pulse", 1598974, 1848),
    ("filled/lightbulb_sparkle", 1600822, 3742),
    ("filled/likert", 1604564, 1506),
    ("filled/line", 1606070, 375),
    ("filled/line_dashes", 1606445, 1330),
    ("filled/line_flow_diagonal_up_right", 1607775, 433),
    ("filled/line_horizontal_1", 1608208, 253),
    ("filled/line_horizontal_1_dashes", 1608461, 516),
    ("filled/line_horizontal_2_dashes_solid", 1608977, 609),
    ("filled/line_horizontal_3", 1609586, 709),
    ("filled/line_horizontal_4", 1610295, 599),
    ("filled/line_style", 1610894, 742),
    ("filled/line_style_sketch", 1611636, 2867),
    ("filled/line_thickness", 1614503, 493),
    ("filled/link", 1614996, 924),
    ("filled/link_add", 1615920, 1431),
    ("filled/link_dismiss", 1617351, 1526),
    ("filled/link_edit", 1618877, 1612),
    ("filled/link_multiple", 1620489, 869),
    ("filled/link_off", 1621358, 1213),
    ("filled/link_person", 1622571, 1172),
    ("filled/link_settings", 1623743, 1958),
    ("filled/link_square", 1625701, 1026),
    ("filled/list", 1626727, 622),
    ("filled/list_bar", 1627349, 797),
    ("filled/live", 1628146, 1525),
    ("filled/live_off", 1629671, 1380),
    ("filled/local_language", 1631051, 1191),
    ("filled/location", 1632242, 673),
    ("filled/location_add", 1632915, 859),
    ("filled/location_arrow", 1633774, 406),
    ("filled/location_checkmark", 1634180, 831),
    ("filled/location_dismiss", 1635011, 1270),
    ("filled/location_live", 1636281, 1326),
    ("filled/location_off", 1637607, 1092),
    ("filled/location_ripple", 1638699, 1741),
    ("filled/location_settings", 1640440, 1831),
    ("filled/location_target_square", 1642271, 1054),
    ("filled/lock_closed", 1643325, 578),
    ("filled/lock_closed_key", 1643903, 1178),
    ("filled/lock_closed_ribbon", 1645081, 1118),
    ("filled/lock_multiple", 1646199, 908),
    ("filled/lock_open", 1647107, 651),
    ("filled/lock_shield", 1647758, 1184),
    ("filled/lottery", 1648942, 1303),
    ("filled/luggage", 1650245, 746),
    ("filled/mail", 1650991, 479),
    ("filled/mail_add", 1651470, 1177),
    ("filled/mail_alert", 1652647, 1325),
    ("filled/mail_all_read", 1653972, 739),
    ("filled/mail_arrow_clockwise", 1654711, 1245),
    ("filled/mail_arrow_double_back", 1655956, 1478),
    ("filled/mail_arrow_up", 1657434, 1086),
    ("filled/mail_attach", 1658520, 1538),
    ("filled/mail_checkmark", 1660058, 1022),
    ("filled/mail_clock", 1661080, 876),
    ("filled/mail_copy", 1661956, 668),
    ("filled/mail_data_bar", 1662624, 1087),
    ("filled/mail_dismiss", 1663711, 1219),
    ("filled/mail_edit", 1664930, 848),
    ("filled/mail_error", 1665778, 1008),
    ("filled/mail_fish_hook", 1666786, 1308),
    ("filled/mail_inbox", 1668094, 548),
    ("filled/mail_inbox_add", 1668642, 1132),
    ("filled/mail_inbox_all", 1669774, 950),
    ("filled/mail_inbox_arrow_right", 1670724, 1355),
    ("filled/mail_inbox_arrow_up", 1672079, 1370),
    ("filled/mail_inbox_checkmark", 1673449, 991),
    ("filled/mail_inbox_dismiss", 1674440, 1183),
    ("filled/mail_link", 1675623, 1488),
    ("filled/mail_list", 1677111, 1344),
    ("filled/mail_multiple", 1678455, 676),
    ("filled/mail_off", 1679131, 809),
    ("filled/mail_open_person", 1679940, 1082),
    ("filled/mail_prohibited", 1681022, 989),
    ("filled/mail_read", 1682011, 608),
    ("filled/mail_read_briefcase", 1682619, 1120),
    ("filled/mail_read_multiple", 1683739, 739),
    ("filled/mail_rewind", 1684478, 977),
    ("filled/mail_template", 1685455, 927),
    ("filled/mail_unread", 1686382, 801),
    ("filled/mail_warning", 1687183, 1144),
    ("filled/map", 1688327, 555),
    ("filled/map_drive", 1688882, 1003),
    ("filled/markdown", 1689885, 927),
    ("filled/match_app_layout", 1690812, 460),
    ("filled/math_format_linear", 1691272, 2205),
    ("filled/math_format_professional", 1693477, 1879),
    ("filled/math_formula", 1695356, 1579),
    ("filled/math_symbols", 1696935, 1590),
    ("filled/maximize", 1698525, 372),
    ("filled/medal", 1698897, 1155),
    ("filled/meet_now", 1700052, 2896),
    ("filled/megaphone", 1702948, 701),
    ("filled/megaphone_circle", 1703649, 698),
    ("filled/megaphone_loud", 1704347, 1403),
    ("filled/megaphone_off", 1705750, 936),
    ("filled/mention", 1706686, 959),
    ("filled/merge", 1707645, 1008),
    ("filled/mic", 1708653, 773),
    ("filled/mic_link", 1709426, 1972),
    ("filled/mic_off", 1711398, 1245),
    ("filled/mic_prohibited", 1712643, 1106),
    ("filled/mic_pulse", 1713749, 1458),
    ("filled/mic_pulse_off", 1715207, 1589),
    ("filled/mic_record", 1716796, 1100),
    ("filled/mic_settings", 1717896, 1758),
    ("filled/mic_sparkle", 1719654, 3749),
    ("filled/mic_sync", 1723403, 1639),
    ("filled/microphone_chat", 1725042, 1300),
    ("filled/microscope", 1726342, 1305),
    ("filled/midi", 1727647, 1068),
    ("filled/midi_off", 1728715, 1321),
    ("filled/mobile_optimized", 1730036, 1310),
    ("filled/mold", 1731346, 2139),
    ("filled/molecule", 1733485, 714),
    ("filled/money", 1734199, 1012),
    ("filled/money_calculator", 1735211, 2211),
    ("filled/money_dismiss", 1737422, 1629),
    ("filled/money_hand", 1739051, 2804),
    ("filled/money_off", 1741855, 1415),
    ("filled/money_settings", 1743270, 2056),
    ("filled/more_circle", 1745326, 711),
    ("filled/more_horizontal", 1746037, 482),
    ("filled/more_vertical", 1746519, 482),
    ("filled/mountain_location_bottom", 1747001, 1561),
    ("filled/mountain_location_top", 1748562, 1333),
    ("filled/mountain_trail", 1749895, 2164),
    ("filled/movies_and_tv", 1752059, 1052),
    ("filled/multiplier_1_2x", 1753111, 2737),
    ("filled/multiplier_1_5x", 1755848, 2012),
    ("filled/multiplier_1_8x", 1757860, 1847),
    ("filled/multiplier_1x", 1759707, 1103),
    ("filled/multiplier_2x", 1760810, 2239),
    ("filled/multiplier_5x", 1763049, 1444),
    ("filled/multiselect_ltr", 1764493, 1493),
    ("filled/multiselect_rtl", 1765986, 1397),
    ("filled/music_note_1", 1767383, 578),
    ("filled/music_note_2", 1767961, 721),
    ("filled/music_note_off_1", 1768682, 849),
    ("filled/music_note_off_2", 1769531, 1120),
    ("filled/my_location", 1770651, 975),
    ("filled/navigation", 1771626, 709),
    ("filled/navigation_briefcase", 1772335, 922),
    ("filled/navigation_person", 1773257, 1037),
    ("filled/navigation_unread", 1774294, 827),
    ("filled/network_check", 1775121, 2348),
    ("filled/new", 1777469, 613),
    ("filled/news", 1778082, 1508),
    ("filled/next", 1779590, 471),
    ("filled/next_frame", 1780061, 452),
    ("filled/note", 1780513, 359),
    ("filled/note_add", 1780872, 1014),
    ("filled/note_edit", 1781886, 762),
    ("filled/notebook", 1782648, 1066),
    ("filled/notebook_add", 1783714, 1769),
    ("filled/notebook_error", 1785483, 1715),
    ("filled/notebook_lightning", 1787198, 1540),
    ("filled/notebook_question_mark", 1788738, 2091),
    ("filled/notebook_section", 1790829, 503),
    ("filled/notebook_section_arrow_right", 1791332, 1062),
    ("filled/notebook_subsection", 1792394, 536),
    ("filled/notebook_sync", 1792930, 2078),
    ("filled/notepad", 1795008, 1172),
    ("filled/notepad_person", 1796180, 1454),
    ("filled/notepad_person_off", 1797634, 1950),
    ("filled/notepad_sparkle", 1799584, 4020),
    ("filled/number_circle_0", 1803604, 900),
    ("filled/number_circle_1", 1804504, 690),
    ("filled/number_circle_2", 1805194, 1455),
    ("filled/number_circle_3", 1806649, 1797),
    ("filled/number_circle_4", 1808446, 558),
    ("filled/number_circle_5", 1809004, 1158),
    ("filled/number_circle_6", 1810162, 929),
    ("filled/number_circle_7", 1811091, 643),
    ("filled/number_circle_8", 1811734, 835),
    ("filled/number_circle_9", 1812569, 930),
    ("filled/number_row", 1813499, 920),
    ("filled/number_symbol", 1814419, 1295),
    ("filled/number_symbol_dismiss", 1815714, 1808),
    ("filled/number_symbol_square", 1817522, 1193),
    ("filled/omega", 1818715, 921),
    ("filled/open", 1819636, 742),
    ("filled/open_folder", 1820378, 1576),
    ("filled/open_off", 1821954, 1222),
    ("filled/options", 1823176, 862),
    ("filled/options_speaker", 1824038, 1644),
    ("filled/organization", 1825682, 910),
    ("filled/organization_add", 1826592, 1188),
    ("filled/organization_horizontal", 1827780, 934),
    ("filled/orientation", 1828714, 1673),
    ("filled/orientation_portrait", 1830387, 1720),
    ("filled/oval", 1832107, 252),
    ("filled/oven", 1832359, 774),
    ("filled/padding_down", 1833133, 1048),
    ("filled/padding_left", 1834181, 1047),
    ("filled/padding_right", 1835228, 1056),
    ("filled/padding_top", 1836284, 1035),
    ("filled/page_fit", 1837319, 1512),
    ("filled/paint_brush", 1838831, 666),
    ("filled/paint_brush_arrow_down", 1839497, 2133),
    ("filled/paint_brush_arrow_up", 1841630, 2113),
    ("filled/paint_brush_sparkle", 1843743, 3885),
    ("filled/paint_brush_subtract", 1847628, 975),
    ("filled/paint_bucket", 1848603, 927),
    ("filled/paint_bucket_brush", 1849530, 2784),
    ("filled/pair", 1852314, 1739),
    ("filled/panel_left", 1854053, 382),
    ("filled/panel_left_add", 1854435, 945),
    ("filled/panel_left_contract", 1855380, 818),
    ("filled/panel_left_expand", 1856198, 829),
    ("filled/panel_left_focus_right", 1857027, 396),
    ("filled/panel_left_header", 1857423, 409),
    ("filled/panel_left_header_add", 1857832, 972),
    ("filled/panel_left_header_key", 1858804, 946),
    ("filled/panel_left_key", 1859750, 923),
    ("filled/panel_left_text", 1860673, 862),
    ("filled/panel_left_text_add", 1861535, 1427),
    ("filled/panel_left_text_dismiss", 1862962, 1522),
    ("filled/panel_right", 1864484, 376),
    ("filled/panel_right_contract", 1864860, 838),
    ("filled/panel_right_cursor", 1865698, 813),
    ("filled/panel_right_gallery", 1866511, 398),
    ("filled/panel_top_gallery", 1866909, 399),
    ("filled/password", 1867308, 1500),
    ("filled/password_clock", 1868808, 1693),
    ("filled/patch", 1870501, 1789),
    ("filled/patient", 1872290, 1088),
    ("filled/pause", 1873378, 512),
    ("filled/pause_circle", 1873890, 559),
    ("filled/payment", 1874449, 453),
    ("filled/payment_wireless", 1874902, 1150),
    ("filled/pen", 1876052, 726),
    ("filled/pen_dismiss", 1876778, 1262),
    ("filled/pen_off", 1878040, 939),
    ("filled/pen_prohibited", 1878979, 1126),
    ("filled/pen_sparkle", 1880105, 4033),
    ("filled/pen_sync", 1884138, 1620),
    ("filled/people", 1885758, 1010),
    ("filled/people_add", 1886768, 1129),
    ("filled/people_audience", 1887897, 1092),
    ("filled/people_call", 1888989, 971),
    ("filled/people_chat", 1889960, 1328),
    ("filled/people_checkmark", 1891288, 1025),
    ("filled/people_communication", 1892313, 1559),
    ("filled/people_community", 1893872, 1210),
    ("filled/people_community_add", 1895082, 1533),
    ("filled/people_edit", 1896615, 892),
    ("filled/people_error", 1897507, 1027),
    ("filled/people_interwoven", 1898534, 1100),
    ("filled/people_link", 1899634, 1542),
    ("filled/people_list", 1901176, 1156),
    ("filled/people_lock", 1902332, 1105),
    ("filled/people_money", 1903437, 1142),
    ("filled/people_prohibited", 1904579, 997),
    ("filled/people_queue", 1905576, 1391),
    ("filled/people_search", 1906967, 1171),
    ("filled/people_settings", 1908138, 1651),
    ("filled/people_star", 1909789, 1101),
    ("filled/people_subtract", 1910890, 890),
    ("filled/people_swap", 1911780, 1202),
    ("filled/people_sync", 1912982, 1561),
    ("filled/people_team", 1914543, 1175),
    ("filled/people_team_add", 1915718, 2008),
    ("filled/people_team_delete", 1917726, 2066),
    ("filled/people_team_toolbox", 1919792, 1808),
    ("filled/person", 1921600, 668),
    ("filled/person_accounts", 1922268, 1076),
    ("filled/person_add", 1923344, 1629),
    ("filled/person_alert", 1924973, 1313),
    ("filled/person_alert_off", 1926286, 1695),
    ("filled/person_arrow_back", 1927981, 1225),
    ("filled/person_arrow_left", 1929206, 1494),
    ("filled/person_arrow_right", 1930700, 1503),
    ("filled/person_available", 1932203, 1195),
    ("filled/person_board", 1933398, 975),
    ("filled/person_board_add", 1934373, 1586),
    ("filled/person_briefcase", 1935959, 933),
    ("filled/person_call", 1936892, 1293),
    ("filled/person_chat", 1938185, 1327),
    ("filled/person_circle", 1939512, 527),
    ("filled/person_circle_off", 1940039, 924),
    ("filled/person_clock", 1940963, 952),
    ("filled/person_delete", 1941915, 1669),
    ("filled/person_edit", 1943584, 963),
    ("filled/person_error", 1944547, 1021),
    ("filled/person_feedback", 1945568, 784),
    ("filled/person_guest", 1946352, 868),
    ("filled/person_head_hint", 1947220, 2360),
    ("filled/person_heart", 1949580, 996),
    ("filled/person_home", 1950576, 977),
    ("filled/person_info", 1951553, 1244),
    ("filled/person_key", 1952797, 1283),
    ("filled/person_lightbulb", 1954080, 1015),
    ("filled/person_link", 1955095, 1668),
    ("filled/person_lock", 1956763, 1082),
    ("filled/person_mail", 1957845, 1004),
    ("filled/person_money", 1958849, 1439),
    ("filled/person_note", 1960288, 1359),
    ("filled/person_passkey", 1961647, 1201),
    ("filled/person_phone", 1962848, 1062),
    ("filled/person_pill", 1963910, 1223),
    ("filled/person_prohibited", 1965133, 1227),
    ("filled/person_question_mark", 1966360, 1797),
    ("filled/person_ribbon", 1968157, 1027),
    ("filled/person_search", 1969184, 1171),
    ("filled/person_shield", 1970355, 1025),
    ("filled/person_sound_spatial", 1971380, 2260),
    ("filled/person_square", 1973640, 556),
    ("filled/person_square_add", 1974196, 1134),
    ("filled/person_square_checkmark", 1975330, 1030),
    ("filled/person_star", 1976360, 1158),
    ("filled/person_starburst", 1977518, 2045),
    ("filled/person_subtract", 1979563, 903),
    ("filled/person_support", 1980466, 1596),
    ("filled/person_swap", 1982062, 1610),
    ("filled/person_sync", 1983672, 1561),
    ("filled/person_tag", 1985233, 1162),
    ("filled/person_tentative", 1986395, 1103),
    ("filled/person_voice", 1987498, 1466),
    ("filled/person_walking", 1988964, 1743),
    ("filled/person_warning", 1990707, 1199),
    ("filled/phone", 1991906, 433),
    ("filled/phone_add", 1992339, 1290),
    ("filled/phone_arrow_right", 1993629, 1312),
    ("filled/phone_briefcase", 1994941, 837),
    ("filled/phone_chat", 1995778, 1228),
    ("filled/phone_checkmark", 1997006, 964),
    ("filled/phone_desktop", 1997970, 1048),
    ("filled/phone_dismiss", 1999018, 1420),
    ("filled/phone_edit", 2000438, 976),
    ("filled/phone_footer_arrow_down", 2001414, 909),
    ("filled/phone_header_arrow_up", 2002323, 916),
    ("filled/phone_key", 2003239, 993),
    ("filled/phone_laptop", 2004232, 940),
    ("filled/phone_link_setup", 2005172, 1580),
    ("filled/phone_lock", 2006752, 1036),
    ("filled/phone_multiple", 2007788, 643),
    ("filled/phone_multiple_settings", 2008431, 1800),
    ("filled/phone_page_header", 2010231, 304),
    ("filled/phone_pagination", 2010535, 904),
    ("filled/phone_person", 2011439, 845),
    ("filled/phone_screen_time", 2012284, 817),
    ("filled/phone_shake", 2013101, 3150),
    ("filled/phone_span_in", 2016251, 2018),
    ("filled/phone_span_out", 2018269, 2342),
    ("filled/phone_speaker", 2020611, 1977),
    ("filled/phone_status_bar", 2022588, 473),
    ("filled/phone_subtract", 2023061, 888),
    ("filled/phone_tablet", 2023949, 1141),
    ("filled/phone_update", 2025090, 1047),
    ("filled/phone_update_checkmark", 2026137, 1440),
    ("filled/phone_vertical_scroll", 2027577, 996),
    ("filled/phone_vibrate", 2028573, 1712),
    ("filled/photo_filter", 2030285, 675),
    ("filled/pi", 2030960, 923),
    ("filled/picture_in_picture", 2031883, 497),
    ("filled/picture_in_picture_enter", 2032380, 814),
    ("filled/picture_in_picture_exit", 2033194, 824),
    ("filled/pill", 2034018, 898),
    ("filled/pin", 2034916, 597),
    ("filled/pin_off", 2035513, 778),
    ("filled/pipeline", 2036291, 385),
    ("filled/pivot", 2036676, 1462),
    ("filled/planet", 2038138, 2206),
    ("filled/plant_cattail", 2040344, 1737),
    ("filled/plant_grass", 2042081, 1754),
    ("filled/plant_ragweed", 2043835, 895),
    ("filled/play", 2044730, 306),
    ("filled/play_circle", 2045036, 453),
    ("filled/play_circle_hint", 2045489, 3136),
    ("filled/play_circle_hint_half", 2048625, 2450),
    ("filled/play_circle_sparkle", 2051075, 3629),
    ("filled/plug_connected", 2054704, 1020),
    ("filled/plug_connected_settings", 2055724, 2137),
    ("filled/plug_disconnected", 2057861, 1184),
    ("filled/plug_puzzle", 2059045, 1430),
    ("filled/point_scan", 2060475, 1278),
    ("filled/poll", 2061753, 690),
    ("filled/poll_horizontal", 2062443, 752),
    ("filled/poll_off", 2063195, 1057),
    ("filled/port_hdmi", 2064252, 1070),
    ("filled/port_micro_usb", 2065322, 710),
    ("filled/port_usb_a", 2066032, 500),
    ("filled/port_usb_c", 2066532, 659),
    ("filled/position_backward", 2067191, 662),
    ("filled/position_forward", 2067853, 568),
    ("filled/position_to_back", 2068421, 938),
    ("filled/position_to_front", 2069359, 931),
    ("filled/power", 2070290, 868),
    ("filled/predictions", 2071158, 1474),
    ("filled/premium", 2072632, 841),
    ("filled/premium_person", 2073473, 1354),
    ("filled/presence_available", 2074827, 565),
    ("filled/presence_away", 2075392, 482),
    ("filled/presence_busy", 2075874, 247),
    ("filled/presence_dnd", 2076121, 390),
    ("filled/presenter", 2076511, 693),
    ("filled/presenter_off", 2077204, 1148),
    ("filled/preview_link", 2078352, 1143),
    ("filled/previous", 2079495, 467),
    ("filled/previous_frame", 2079962, 512),
    ("filled/print", 2080474, 860),
    ("filled/print_add", 2081334, 1396),
    ("filled/production", 2082730, 1172),
    ("filled/production_checkmark", 2083902, 1477),
    ("filled/prohibited", 2085379, 595),
    ("filled/prohibited_multiple", 2085974, 836),
    ("filled/projection_screen", 2086810, 505),
    ("filled/projection_screen_dismiss", 2087315, 1181),
    ("filled/projection_screen_text", 2088496, 946),
    ("filled/prompt", 2089442, 2194),
    ("filled/protocol_handler", 2091636, 710),
    ("filled/pulse", 2092346, 683),
    ("filled/pulse_square", 2093029, 887),
    ("filled/puzzle_cube", 2093916, 417),
    ("filled/puzzle_cube_piece", 2094333, 786),
    ("filled/puzzle_piece", 2095119, 782),
    ("filled/qr_code", 2095901, 1126),
    ("filled/question", 2097027, 890),
    ("filled/question_circle", 2097917, 893),
    ("filled/quiz", 2098810, 1435),
    ("filled/quiz_new", 2100245, 1943),
    ("filled/radio_button", 2102188, 729),
    ("filled/rating_mature", 2102917, 758),
    ("filled/ratio_one_to_one", 2103675, 1232),
    ("filled/re_order", 2104907, 461),
    ("filled/re_order_dots_horizontal", 2105368, 812),
    ("filled/re_order_dots_vertical", 2106180, 812),
    ("filled/re_order_vertical", 2106992, 453),
    ("filled/read_aloud", 2107445, 1733),
    ("filled/reading_list", 2109178, 1150),
    ("filled/reading_list_add", 2110328, 2001),
    ("filled/reading_mode_mobile", 2112329, 1278),
    ("filled/real_estate", 2113607, 948),
    ("filled/receipt", 2114555, 814),
    ("filled/receipt_add", 2115369, 1284),
    ("filled/receipt_bag", 2116653, 1406),
    ("filled/receipt_cube", 2118059, 1440),
    ("filled/receipt_money", 2119499, 1261),
    ("filled/receipt_play", 2120760, 1039),
    ("filled/receipt_sparkles", 2121799, 3643),
    ("filled/record", 2125442, 359),
    ("filled/record_stop", 2125801, 384),
    ("filled/rectangle_landscape", 2126185, 280),
    ("filled/rectangle_landscape_hint_copy", 2126465, 2612),
    ("filled/rectangle_landscape_sparkle", 2129077, 3581),
    ("filled/rectangle_landscape_sync", 2132658, 1337),
    ("filled/rectangle_landscape_sync_off", 2133995, 1643),
    ("filled/rectangle_portrait", 2135638, 281),
    ("filled/remix_add", 2135919, 991),
    ("filled/rename", 2136910, 747),
    ("filled/rename_a", 2137657, 1144),
    ("filled/replay", 2138801, 895),
    ("filled/resize", 2139696, 947),
    ("filled/resize_image", 2140643, 1195),
    ("filled/resize_large", 2141838, 1273),
    ("filled/resize_small", 2143111, 1235),
    ("filled/resize_table", 2144346, 1082),
    ("filled/resize_video", 2145428, 1633),
    ("filled/reward", 2147061, 784),
    ("filled/rewind", 2147845, 565),
    ("filled/rhombus", 2148410, 354),
    ("filled/ribbon", 2148764, 493),
    ("filled/ribbon_add", 2149257, 1273),
    ("filled/ribbon_off", 2150530, 869),
    ("filled/ribbon_star", 2151399, 901),
    ("filled/road", 2152300, 746),
    ("filled/road_cone", 2153046, 693),
    ("filled/rocket", 2153739, 2467),
    ("filled/rotate_left", 2156206, 934),
    ("filled/rotate_right", 2157140, 928),
    ("filled/router", 2158068, 928),
    ("filled/router_off", 2158996, 1610),
    ("filled/row_child", 2160606, 527),
    ("filled/row_triple", 2161133, 707),
    ("filled/rss", 2161840, 973),
    ("filled/ruler", 2162813, 763),
    ("filled/run", 2163576, 1611),
    ("filled/sanitize", 2165187, 2876),
    ("filled/save", 2168063, 710),
    ("filled/save_arrow_right", 2168773, 1262),
    ("filled/save_copy", 2170035, 961),
    ("filled/save_edit", 2170996, 1151),
    ("filled/save_multiple", 2172147, 946),
    ("filled/save_sync", 2173093, 1739),
    ("filled/savings", 2174832, 1973),
    ("filled/scale_fill", 2176805, 1966),
    ("filled/scale_fit", 2178771, 1115),
    ("filled/scales", 2179886, 879),
    ("filled/scan", 2180765, 1410),
    ("filled/scan_camera", 2182175, 1403),
    ("filled/scan_dash", 2183578, 1001),
    ("filled/scan_object", 2184579, 1191),
    ("filled/scan_person", 2185770, 1583),
    ("filled/scan_qr_code", 2187353, 957),
    ("filled/scan_table", 2188310, 1289),
    ("filled/scan_text", 2189599, 1862),
    ("filled/scan_thumb_up", 2191461, 1725),
    ("filled/scan_thumb_up_off", 2193186, 2061),
    ("filled/scan_type", 2195247, 1275),
    ("filled/scan_type_checkmark", 2196522, 1589),
    ("filled/scan_type_off", 2198111, 2537),
    ("filled/scratchpad", 2200648, 1569),
    ("filled/screen_search", 2202217, 815),
    ("filled/screenshot", 2203032, 1116),
    ("filled/screenshot_record", 2204148, 1382),
    ("filled/script", 2205530, 829),
    ("filled/search", 2206359, 545),
    ("filled/search_info", 2206904, 714),
    ("filled/search_sparkle", 2207618, 3307),
    ("filled/search_square", 2210925, 708),
    ("filled/search_visual", 2211633, 1281),
    ("filled/seat", 2212914, 742),
    ("filled/seat_add", 2213656, 1403),
    ("filled/select_all_off", 2215059, 516),
    ("filled/select_all_on", 2215575, 831),
    ("filled/select_object", 2216406, 1036),
    ("filled/select_object_skew", 2217442, 2303),
    ("filled/select_object_skew_dismiss", 2219745, 2503),
    ("filled/select_object_skew_edit", 2222248, 2180),
    ("filled/send", 2224428, 580),
    ("filled/send_beaker", 2225008, 1153),
    ("filled/send_clock", 2226161, 995),
    ("filled/send_copy", 2227156, 1626),
    ("filled/send_person", 2228782, 988),
    ("filled/serial_port", 2229770, 2268),
    ("filled/serial_port_off", 2232038, 1643),
    ("filled/server", 2233681, 724),
    ("filled/server_link", 2234405, 1615),
    ("filled/service_bell", 2236020, 739),
    ("filled/settings", 2236759, 1981),
    ("filled/settings_chat", 2238740, 2693),
    ("filled/settings_cog_multiple", 2241433, 3394),
    ("filled/shape_exclude", 2244827, 474),
    ("filled/shape_intersect", 2245301, 977),
    ("filled/shape_organic", 2246278, 893),
    ("filled/shape_subtract", 2247171, 718),
    ("filled/shape_union", 2247889, 372),
    ("filled/shapes", 2248261, 431),
    ("filled/share", 2248692, 1314),
    ("filled/share_android", 2250006, 947),
    ("filled/share_close_tray", 2250953, 742),
    ("filled/share_ios", 2251695, 767),
    ("filled/share_multiple", 2252462, 1360),
    ("filled/share_screen_person", 2253822, 714),
    ("filled/share_screen_person_overlay", 2254536, 833),
    ("filled/share_screen_person_overlay_inside", 2255369, 658),
    ("filled/share_screen_person_p", 2256027, 982),
    ("filled/share_screen_start", 2257009, 741),
    ("filled/share_screen_stop", 2257750, 799),
    ("filled/shield", 2258549, 435),
    ("filled/shield_add", 2258984, 1141),
    ("filled/shield_arrow_right", 2260125, 1179),
    ("filled/shield_badge", 2261304, 1497),
    ("filled/shield_checkmark", 2262801, 1037),
    ("filled/shield_dismiss", 2263838, 995),
    ("filled/shield_error", 2264833, 824),
    ("filled/shield_globe", 2265657, 1456),
    ("filled/shield_keyhole", 2267113, 720),
    ("filled/shield_lock", 2267833, 1077),
    ("filled/shield_prohibited", 2268910, 1019),
    ("filled/shield_question", 2269929, 1048),
    ("filled/shield_settings", 2270977, 1759),
    ("filled/shield_task", 2272736, 756),
    ("filled/shifts", 2273492, 490),
    ("filled/shifts_30_minutes", 2273982, 2700),
    ("filled/shifts_activity", 2276682, 1806),
    ("filled/shifts_add", 2278488, 1167),
    ("filled/shifts_availability", 2279655, 1297),
    ("filled/shifts_checkmark", 2280952, 1069),
    ("filled/shifts_day", 2282021, 1758),
    ("filled/shifts_open", 2283779, 981),
    ("filled/shifts_prohibited", 2284760, 1036),
    ("filled/shifts_question_mark", 2285796, 1663),
    ("filled/shifts_team", 2287459, 1409),
    ("filled/shopping_bag", 2288868, 664),
    ("filled/shopping_bag_add", 2289532, 1268),
    ("filled/shopping_bag_arrow_left", 2290800, 1407),
    ("filled/shopping_bag_checkmark", 2292207, 1159),
    ("filled/shopping_bag_dismiss", 2293366, 1358),
    ("filled/shopping_bag_pause", 2294724, 1131),
    ("filled/shopping_bag_percent", 2295855, 1659),
    ("filled/shopping_bag_play", 2297514, 1705),
    ("filled/shopping_bag_tag", 2299219, 1249),
    ("filled/shortpick", 2300468, 2260),
    ("filled/showerhead", 2302728, 1553),
    ("filled/sign_out", 2304281, 1216),
    ("filled/signature", 2305497, 1773),
    ("filled/sim", 2307270, 595),
    ("filled/sine_wave_dots", 2307865, 1631),
    ("filled/skip_back_10", 2309496, 1761),
    ("filled/skip_back_15", 2311257, 1922),
    ("filled/skip_forward_10", 2313179, 1877),
    ("filled/skip_forward_15", 2315056, 1990),
    ("filled/skip_forward_30", 2317046, 2484),
    ("filled/skip_forward_tab", 2319530, 1011),
    ("filled/slash_forward", 2320541, 372),
    ("filled/sleep", 2320913, 1043),
    ("filled/slide_add", 2321956, 896),
    ("filled/slide_arrow_forward", 2322852, 1353),
    ("filled/slide_arrow_right", 2324205, 1275),
    ("filled/slide_content", 2325480, 873),
    ("filled/slide_eraser", 2326353, 773),
    ("filled/slide_grid", 2327126, 1112),
    ("filled/slide_hide", 2328238, 2823),
    ("filled/slide_layout", 2331061, 646),
    ("filled/slide_link", 2331707, 1339),
    ("filled/slide_microphone", 2333046, 1428),
    ("filled/slide_multiple", 2334474, 454),
    ("filled/slide_multiple_arrow_right", 2334928, 1036),
    ("filled/slide_multiple_search", 2335964, 964),
    ("filled/slide_play", 2336928, 660),
    ("filled/slide_record", 2337588, 1178),
    ("filled/slide_search", 2338766, 1155),
    ("filled/slide_settings", 2339921, 1427),
    ("filled/slide_size", 2341348, 1125),
    ("filled/slide_text", 2342473, 709),
    ("filled/slide_text_call", 2343182, 1530),
    ("filled/slide_text_cursor", 2344712, 1085),
    ("filled/slide_text_edit", 2345797, 1124),
    ("filled/slide_text_multiple", 2346921, 893),
    ("filled/slide_text_person", 2347814, 1172),
    ("filled/slide_text_sparkle", 2348986, 4012),
    ("filled/slide_text_title", 2352998, 407),
    ("filled/slide_text_title_add", 2353405, 1032),
    ("filled/slide_text_title_checkmark", 2354437, 928),
    ("filled/slide_text_title_edit", 2355365, 822),
    ("filled/slide_transition", 2356187, 359),
    ("filled/smartwatch", 2356546, 624),
    ("filled/smartwatch_dot", 2357170, 919),
    ("filled/snooze", 2358089, 981),
    ("filled/sound_source", 2359070, 1430),
    ("filled/sound_wave_circle", 2360500, 839),
    ("filled/sound_wave_circle_add", 2361339, 1466),
    ("filled/sound_wave_circle_sparkle", 2362805, 3984),
    ("filled/sound_wave_circle_sparkle_off", 2366789, 4175),
    ("filled/sound_wave_circle_subtract", 2370964, 1260),
    ("filled/space_3d", 2372224, 713),
    ("filled/spacebar", 2372937, 320),
    ("filled/sparkle", 2373257, 2780),
    ("filled/sparkle_action", 2376037, 2181),
    ("filled/sparkle_circle", 2378218, 1296),
    ("filled/sparkle_circle_off", 2379514, 1487),
    ("filled/sparkle_info", 2381001, 3101),
    ("filled/sparkle_off", 2384102, 2882),
    ("filled/spatula_spoon", 2386984, 1947),
    ("filled/speaker_0", 2388931, 458),
    ("filled/speaker_1", 2389389, 852),
    ("filled/speaker_2", 2390241, 1201),
    ("filled/speaker_bluetooth", 2391442, 1197),
    ("filled/speaker_box", 2392639, 670),
    ("filled/speaker_edit", 2393309, 1384),
    ("filled/speaker_mute", 2394693, 973),
    ("filled/speaker_off", 2395666, 1254),
    ("filled/speaker_settings", 2396920, 1518),
    ("filled/speaker_usb", 2398438, 909),
    ("filled/split_horizontal", 2399347, 466),
    ("filled/split_vertical", 2399813, 465),
    ("filled/sport", 2400278, 1557),
    ("filled/sport_american_football", 2401835, 820),
    ("filled/sport_baseball", 2402655, 2830),
    ("filled/sport_basketball", 2405485, 2468),
    ("filled/sport_cricket_ball", 2407953, 1624),
    ("filled/sport_cricket_bat", 2409577, 721),
    ("filled/sport_hockey", 2410298, 1930),
    ("filled/sport_soccer", 2412228, 962),
    ("filled/square", 2413190, 280),
    ("filled/square_arrow_forward", 2413470, 944),
    ("filled/square_dovetail_joint", 2414414, 666),
    ("filled/square_hint", 2415080, 1340),
    ("filled/square_hint_apps", 2416420, 1668),
    ("filled/square_hint_hexagon", 2418088, 1855),
    ("filled/square_hint_sparkles", 2419943, 3659),
    ("filled/square_multiple", 2423602, 575),
    ("filled/square_shadow", 2424177, 503),
    ("filled/square_text_arrow_repeat_all", 2424680, 2301),
    ("filled/stack", 2426981, 622),
    ("filled/stack_add", 2427603, 1289),
    ("filled/stack_arrow_forward", 2428892, 1257),
    ("filled/stack_off", 2430149, 1140),
    ("filled/stack_star", 2431289, 1268),
    ("filled/stack_vertical", 2432557, 718),
    ("filled/star", 2433275, 545),
    ("filled/star_add", 2433820, 1293),
    ("filled/star_arrow_back", 2435113, 1163),
    ("filled/star_arrow_right_end", 2436276, 1245),
    ("filled/star_arrow_right_start", 2437521, 1166),
    ("filled/star_checkmark", 2438687, 1038),
    ("filled/star_dismiss", 2439725, 1283),
    ("filled/star_edit", 2441008, 884),
    ("filled/star_emphasis", 2441892, 1496),
    ("filled/star_half", 2443388, 470),
    ("filled/star_line_horizontal_3", 2443858, 1243),
    ("filled/star_off", 2445101, 814),
    ("filled/star_one_quarter", 2445915, 364),
    ("filled/star_prohibited", 2446279, 1145),
    ("filled/star_settings", 2447424, 1655),
    ("filled/star_three_quarter", 2449079, 498),
    ("filled/status", 2449577, 872),
    ("filled/step", 2450449, 363),
    ("filled/steps", 2450812, 671),
    ("filled/stethoscope", 2451483, 1307),
    ("filled/sticker", 2452790, 1283),
    ("filled/sticker_add", 2454073, 1887),
    ("filled/stop", 2455960, 276),
    ("filled/storage", 2456236, 584),
    ("filled/store_microsoft", 2456820, 535),
    ("filled/stream", 2457355, 827),
    ("filled/street_sign", 2458182, 628),
    ("filled/style_guide", 2458810, 931),
    ("filled/sub_grid", 2459741, 758),
    ("filled/subtitles", 2460499, 878),
    ("filled/subtract", 2461377, 314),
    ("filled/subtract_circle", 2461691, 505),
    ("filled/subtract_parentheses", 2462196, 986),
    ("filled/subtract_square", 2463182, 414),
    ("filled/surface_earbuds", 2463596, 1597),
    ("filled/surface_hub", 2465193, 951),
    ("filled/swimming_pool", 2466144, 1692),
    ("filled/swipe_down", 2467836, 856),
    ("filled/swipe_right", 2468692, 856),
    ("filled/swipe_up", 2469548, 870),
    ("filled/symbols", 2470418, 2539),
    ("filled/syringe", 2472957, 1403),
    ("filled/system", 2474360, 451),
    ("filled/tab", 2474811, 426),
    ("filled/tab_add", 2475237, 997),
    ("filled/tab_arrow_left", 2476234, 956),
    ("filled/tab_desktop", 2477190, 349),
    ("filled/tab_desktop_arrow_clockwise", 2477539, 1187),
    ("filled/tab_desktop_bottom", 2478726, 379),
    ("filled/tab_desktop_image", 2479105, 930),
    ("filled/tab_desktop_link", 2480035, 1404),
    ("filled/tab_desktop_multiple", 2481439, 582),
    ("filled/tab_desktop_multiple_bottom", 2482021, 631),
    ("filled/tab_desktop_multiple_sparkle", 2482652, 3605),
    ("filled/tab_desktop_search", 2486257, 959),
    ("filled/tab_group", 2487216, 673),
    ("filled/tab_in_private", 2487889, 850),
    ("filled/tab_inprivate_account", 2488739, 995),
    ("filled/tab_prohibited", 2489734, 932),
    ("filled/tab_shield_dismiss", 2490666, 1701),
    ("filled/table", 2492367, 462),
    ("filled/table_add", 2492829, 1134),
    ("filled/table_alt_text", 2493963, 873),
    ("filled/table_arrow_repeat_all", 2494836, 2041),
    ("filled/table_arrow_up", 2496877, 1446),
    ("filled/table_bottom_row", 2498323, 622),
    ("filled/table_cell_add", 2498945, 1080),
    ("filled/table_cell_center", 2500025, 429),
    ("filled/table_cell_center_arrow_repeat_all", 2500454, 1971),
    ("filled/table_cell_center_edit", 2502425, 843),
    ("filled/table_cell_center_link", 2503268, 1445),
    ("filled/table_cell_center_search", 2504713, 978),
    ("filled/table_cell_cross", 2505691, 495),
    ("filled/table_cell_cross_brush", 2506186, 2179),
    ("filled/table_cell_edit", 2508365, 957),
    ("filled/table_cells_merge", 2509322, 1064),
    ("filled/table_cells_split", 2510386, 384),
    ("filled/table_column_top_bottom", 2510770, 458),
    ("filled/table_column_top_bottom_arrow_repeat_all", 2511228, 1960),
    ("filled/table_column_top_bottom_edit", 2513188, 856),
    ("filled/table_column_top_bottom_link", 2514044, 1493),
    ("filled/table_column_top_bottom_search", 2515537, 986),
    ("filled/table_cursor", 2516523, 896),
    ("filled/table_delete_column", 2517419, 1493),
    ("filled/table_delete_row", 2518912, 1490),
    ("filled/table_dismiss", 2520402, 1238),
    ("filled/table_edit", 2521640, 1216),
    ("filled/table_freeze_column", 2522856, 471),
    ("filled/table_freeze_column_and_row", 2523327, 480),
    ("filled/table_freeze_column_and_row_dismiss", 2523807, 1255),
    ("filled/table_freeze_column_dismiss", 2525062, 1256),
    ("filled/table_freeze_row", 2526318, 475),
    ("filled/table_freeze_row_dismiss", 2526793, 1254),
    ("filled/table_insert_column", 2528047, 613),
    ("filled/table_insert_row", 2528660, 621),
    ("filled/table_lightning", 2529281, 824),
    ("filled/table_link", 2530105, 1527),
    ("filled/table_lock", 2531632, 1010),
    ("filled/table_move_above", 2532642, 1181),
    ("filled/table_move_below", 2533823, 1214),
    ("filled/table_move_left", 2535037, 1177),
    ("filled/table_move_right", 2536214, 1191),
    ("filled/table_multiple", 2537405, 762),
    ("filled/table_offset", 2538167, 389),
    ("filled/table_offset_add", 2538556, 1029),
    ("filled/table_offset_less_than_or_equal_to", 2539585, 1094),
    ("filled/table_offset_settings", 2540679, 1551),
    ("filled/table_resize_column", 2542230, 1693),
    ("filled/table_resize_row", 2543923, 1714),
    ("filled/table_search", 2545637, 1060),
    ("filled/table_select_range", 2546697, 527),
    ("filled/table_settings", 2547224, 1663),
    ("filled/table_simple", 2548887, 372),
    ("filled/table_simple_checkmark", 2549259, 690),
    ("filled/table_simple_exclude", 2549949, 468),
    ("filled/table_simple_include", 2550417, 733),
    ("filled/table_simple_multiple", 2551150, 548),
    ("filled/table_sparkle", 2551698, 3862),
    ("filled/table_stack_above", 2555560, 592),
    ("filled/table_stack_below", 2556152, 636),
    ("filled/table_stack_left", 2556788, 661),
    ("filled/table_stack_right", 2557449, 611),
    ("filled/table_switch", 2558060, 1252),
    ("filled/tablet", 2559312, 515),
    ("filled/tablet_laptop", 2559827, 862),
    ("filled/tablet_speaker", 2560689, 2357),
    ("filled/tabs", 2563046, 598),
    ("filled/tag", 2563644, 636),
    ("filled/tag_add", 2564280, 1292),
    ("filled/tag_dismiss", 2565572, 1450),
    ("filled/tag_edit", 2567022, 1112),
    ("filled/tag_error", 2568134, 1299),
    ("filled/tag_lock", 2569433, 1215),
    ("filled/tag_lock_accent", 2570648, 896),
    ("filled/tag_multiple", 2571544, 1083),
    ("filled/tag_off", 2572627, 945),
    ("filled/tag_percent", 2573572, 1686),
    ("filled/tag_question_mark", 2575258, 1782),
    ("filled/tag_reset", 2577040, 2068),
    ("filled/tag_search", 2579108, 1226),
    ("filled/tap_double", 2580334, 1973),
    ("filled/tap_single", 2582307, 1399),
    ("filled/target", 2583706, 701),
    ("filled/target_add", 2584407, 1569),
    ("filled/target_arrow", 2585976, 1834),
    ("filled/target_dismiss", 2587810, 1934),
    ("filled/target_edit", 2589744, 1556),
    ("filled/target_sparkle", 2591300, 3730),
    ("filled/task_list_add", 2595030, 2281),
    ("filled/task_list_ltr", 2597311, 1808),
    ("filled/task_list_rtl", 2599119, 1651),
    ("filled/task_list_square_add", 2600770, 1699),
    ("filled/task_list_square_database", 2602469, 1953),
    ("filled/task_list_square_ltr", 2604422, 1268),
    ("filled/task_list_square_person", 2605690, 1632),
    ("filled/task_list_square_rtl", 2607322, 1230),
    ("filled/task_list_square_sparkle", 2608552, 4313),
    ("filled/tasks_app", 2612865, 2077),
    ("filled/teaching", 2614942, 2255),
    ("filled/teardrop_bottom_right", 2617197, 258),
    ("filled/teddy", 2617455, 1068),
    ("filled/temperature", 2618523, 1012),
    ("filled/temperature_degree_celsius", 2619535, 1166),
    ("filled/temperature_degree_fahrenheit", 2620701, 577),
    ("filled/tent", 2621278, 896),
    ("filled/tetris_app", 2622174, 557),
    ("filled/text_add_space_after", 2622731, 679),
    ("filled/text_add_space_before", 2623410, 688),
    ("filled/text_add_t", 2624098, 1047),
    ("filled/text_align_center", 2625145, 482),
    ("filled/text_align_center_rotate_270", 2625627, 485),
    ("filled/text_align_center_rotate_90", 2626112, 482),
    ("filled/text_align_distributed", 2626594, 1006),
    ("filled/text_align_distributed_evenly", 2627600, 994),
    ("filled/text_align_distributed_vertical", 2628594, 1014),
    ("filled/text_align_justify", 2629608, 482),
    ("filled/text_align_justify_low", 2630090, 494),
    ("filled/text_align_justify_low_90", 2630584, 494),
    ("filled/text_align_justify_low_rotate_270", 2631078, 485),
    ("filled/text_align_justify_low_rotate_90", 2631563, 494),
    ("filled/text_align_justify_rotate_270", 2632057, 485),
    ("filled/text_align_justify_rotate_90", 2632542, 482),
    ("filled/text_align_left", 2633024, 482),
    ("filled/text_align_left_rotate_270", 2633506, 487),
    ("filled/text_align_left_rotate_90", 2633993, 482),
    ("filled/text_align_right", 2634475, 484),
    ("filled/text_align_right_rotate_270", 2634959, 485),
    ("filled/text_align_right_rotate_90", 2635444, 484),
    ("filled/text_arrow_down_right_column", 2635928, 1060),
    ("filled/text_bold", 2636988, 608),
    ("filled/text_box_settings", 2637596, 1845),
    ("filled/text_bullet_list", 2639441, 1435),
    ("filled/text_bullet_list_270", 2640876, 1457),
    ("filled/text_bullet_list_90", 2642333, 1504),
    ("filled/text_bullet_list_add", 2643837, 1841),
    ("filled/text_bullet_list_ltr", 2645678, 1435),
    ("filled/text_bullet_list_ltr_90", 2647113, 1504),
    ("filled/text_bullet_list_ltr_rotate_270", 2648617, 1457),
    ("filled/text_bullet_list_rtl", 2650074, 1345),
    ("filled/text_bullet_list_square", 2651419, 1289),
    ("filled/text_bullet_list_square_clock", 2652708, 1410),
    ("filled/text_bullet_list_square_edit", 2654118, 1612),
    ("filled/text_bullet_list_square_sparkle", 2655730, 4543),
    ("filled/text_bullet_list_square_warning", 2660273, 1811),
    ("filled/text_bullet_list_tree", 2662084, 1435),
    ("filled/text_case_lowercase", 2663519, 1719),
    ("filled/text_case_title", 2665238, 976),
    ("filled/text_case_uppercase", 2666214, 1064),
    ("filled/text_change_case", 2667278, 1698),
    ("filled/text_clear_formatting", 2668976, 2000),
    ("filled/text_collapse", 2670976, 856),
    ("filled/text_color", 2671832, 688),
    ("filled/text_color_accent", 2672520, 326),
    ("filled/text_column_one", 2672846, 598),
    ("filled/text_column_one_narrow", 2673444, 597),
    ("filled/text_column_one_semi_narrow", 2674041, 597),
    ("filled/text_column_one_wide", 2674638, 597),
    ("filled/text_column_one_wide_lightning", 2675235, 917),
    ("filled/text_column_three", 2676152, 1670),
    ("filled/text_column_two", 2677822, 1086),
    ("filled/text_column_two_left", 2678908, 1066),
    ("filled/text_column_two_right", 2679974, 1086),
    ("filled/text_column_wide", 2681060, 597),
    ("filled/text_continuous", 2681657, 915),
    ("filled/text_density", 2682572, 769),
    ("filled/text_description", 2683341, 784),
    ("filled/text_description_ltr", 2684125, 784),
    ("filled/text_description_rtl", 2684909, 788),
    ("filled/text_direction_horizontal_left", 2685697, 1405),
    ("filled/text_direction_horizontal_ltr", 2687102, 1402),
    ("filled/text_direction_horizontal_right", 2688504, 1402),
    ("filled/text_direction_horizontal_rtl", 2689906, 1405),
    ("filled/text_direction_rotate_270_right", 2691311, 1343),
    ("filled/text_direction_rotate_315_right", 2692654, 1178),
    ("filled/text_direction_rotate_45_right", 2693832, 1196),
    ("filled/text_direction_rotate_90_left", 2695028, 1274),
    ("filled/text_direction_rotate_90_ltr", 2696302, 1269),
    ("filled/text_direction_rotate_90_right", 2697571, 1269),
    ("filled/text_direction_rotate_90_rtl", 2698840, 1274),
    ("filled/text_direction_vertical", 2700114, 1262),
    ("filled/text_edit_style", 2701376, 783),
    ("filled/text_effects", 2702159, 1170),
    ("filled/text_effects_sparkle", 2703329, 4092),
    ("filled/text_expand", 2707421, 982),
    ("filled/text_field", 2708403, 695),
    ("filled/text_first_line", 2709098, 801),
    ("filled/text_font", 2709899, 1298),
    ("filled/text_font_info", 2711197, 1078),
    ("filled/text_font_size", 2712275, 839),
    ("filled/text_font_size_off", 2713114, 1063),
    ("filled/text_footnote", 2714177, 2602),
    ("filled/text_grammar_arrow_left", 2716779, 1445),
    ("filled/text_grammar_arrow_right", 2718224, 1436),
    ("filled/text_grammar_checkmark", 2719660, 1177),
    ("filled/text_grammar_dismiss", 2720837, 1395),
    ("filled/text_grammar_lightning", 2722232, 1008),
    ("filled/text_grammar_settings", 2723240, 1817),
    ("filled/text_grammar_wand", 2725057, 1576),
    ("filled/text_hanging", 2726633, 803),
    ("filled/text_header_1", 2727436, 1024),
    ("filled/text_header_1_lines", 2728460, 1093),
    ("filled/text_header_1_lines_caret", 2729553, 1388),
    ("filled/text_header_2", 2730941, 1031),
    ("filled/text_header_2_lines", 2731972, 1469),
    ("filled/text_header_2_lines_caret", 2733441, 1739),
    ("filled/text_header_3", 2735180, 1167),
    ("filled/text_header_3_lines", 2736347, 1698),
    ("filled/text_header_3_lines_caret", 2738045, 2038),
    ("filled/text_header_4", 2740083, 785),
    ("filled/text_header_4_lines_caret", 2740868, 1305),
    ("filled/text_header_5", 2742173, 1445),
    ("filled/text_header_6", 2743618, 1453),
    ("filled/text_indent_decrease", 2745071, 1131),
    ("filled/text_indent_decrease_ltr", 2746202, 1131),
    ("filled/text_indent_decrease_ltr_90", 2747333, 1057),
    ("filled/text_indent_decrease_ltr_rotate_270", 2748390, 1063),
    ("filled/text_indent_decrease_rotate_270", 2749453, 1063),
    ("filled/text_indent_decrease_rotate_90", 2750516, 1057),
    ("filled/text_indent_decrease_rtl", 2751573, 1070),
    ("filled/text_indent_decrease_rtl_90", 2752643, 1055),
    ("filled/text_indent_decrease_rtl_rotate_270", 2753698, 1037),
    ("filled/text_indent_increase", 2754735, 1098),
    ("filled/text_indent_increase_ltr", 2755833, 1098),
    ("filled/text_indent_increase_ltr_90", 2756931, 1058),
    ("filled/text_indent_increase_ltr_rotate_270", 2757989, 1062),
    ("filled/text_indent_increase_rotate_270", 2759051, 1062),
    ("filled/text_indent_increase_rotate_90", 2760113, 1058),
    ("filled/text_indent_increase_rtl", 2761171, 1104),
    ("filled/text_indent_increase_rtl_90", 2762275, 1089),
    ("filled/text_indent_increase_rtl_rotate_270", 2763364, 1065),
    ("filled/text_italic", 2764429, 394),
    ("filled/text_line_spacing", 2764823, 1327),
    ("filled/text_list_abc_lowercase_ltr", 2766150, 2528),
    ("filled/text_list_abc_uppercase_ltr", 2768678, 2221),
    ("filled/text_list_roman_numeral_lowercase", 2770899, 1324),
    ("filled/text_list_roman_numeral_uppercase", 2772223, 921),
    ("filled/text_more", 2773144, 947),
    ("filled/text_number_format", 2774091, 5955),
    ("filled/text_number_list_ltr", 2780046, 4079),
    ("filled/text_number_list_ltr_90", 2784125, 3894),
    ("filled/text_number_list_ltr_rotate_270", 2788019, 4081),
    ("filled/text_number_list_rotate_270", 2792100, 4132),
    ("filled/text_number_list_rotate_90", 2796232, 3894),
    ("filled/text_number_list_rtl", 2800126, 3958),
    ("filled/text_number_list_rtl_90", 2804084, 4041),
    ("filled/text_number_list_rtl_rotate_270", 2808125, 4017),
    ("filled/text_paragraph", 2812142, 839),
    ("filled/text_paragraph_direction", 2812981, 1255),
    ("filled/text_paragraph_direction_left", 2814236, 814),
    ("filled/text_paragraph_direction_right", 2815050, 814),
    ("filled/text_percent", 2815864, 981),
    ("filled/text_position_behind", 2816845, 1401),
    ("filled/text_position_front", 2818246, 1060),
    ("filled/text_position_line", 2819306, 984),
    ("filled/text_position_square", 2820290, 1864),
    ("filled/text_position_square_left", 2822154, 1346),
    ("filled/text_position_square_right", 2823500, 1346),
    ("filled/text_position_through", 2824846, 2563),
    ("filled/text_position_tight", 2827409, 2328),
    ("filled/text_position_top_bottom", 2829737, 805),
    ("filled/text_proofing_tools", 2830542, 3571),
    ("filled/text_quote", 2834113, 1919),
    ("filled/text_quote_opening", 2836032, 1941),
    ("filled/text_sort_ascending", 2837973, 1349),
    ("filled/text_sort_descending", 2839322, 1337),
    ("filled/text_strikethrough", 2840659, 1311),
    ("filled/text_subscript", 2841970, 1496),
    ("filled/text_superscript", 2843466, 1528),
    ("filled/text_t", 2844994, 479),
    ("filled/text_underline", 2845473, 638),
    ("filled/text_underline_character_u", 2846111, 497),
    ("filled/text_underline_double", 2846608, 3543),
    ("filled/text_word_count", 2850151, 3408),
    ("filled/text_wrap", 2853559, 852),
    ("filled/text_wrap_off", 2854411, 1106),
    ("filled/textbox", 2855517, 838),
    ("filled/textbox_align_bottom", 2856355, 600),
    ("filled/textbox_align_bottom_center", 2856955, 600),
    ("filled/textbox_align_bottom_left", 2857555, 600),
    ("filled/textbox_align_bottom_right", 2858155, 604),
    ("filled/textbox_align_bottom_rotate_90", 2858759, 610),
    ("filled/textbox_align_center", 2859369, 590),
    ("filled/textbox_align_middle", 2859959, 590),
    ("filled/textbox_align_middle_left", 2860549, 590),
    ("filled/textbox_align_middle_right", 2861139, 594),
    ("filled/textbox_align_middle_rotate_90", 2861733, 613),
    ("filled/textbox_align_top", 2862346, 587),
    ("filled/textbox_align_top_center", 2862933, 587),
    ("filled/textbox_align_top_left", 2863520, 587),
    ("filled/textbox_align_top_right", 2864107, 591),
    ("filled/textbox_align_top_rotate_90", 2864698, 617),
    ("filled/textbox_checkmark", 2865315, 1314),
    ("filled/textbox_more", 2866629, 1592),
    ("filled/textbox_rotate_90", 2868221, 865),
    ("filled/textbox_settings", 2869086, 1845),
    ("filled/thinking", 2870931, 656),
    ("filled/threat_actor", 2871587, 848),
    ("filled/thumb_dislike", 2872435, 741),
    ("filled/thumb_like", 2873176, 773),
    ("filled/thumb_like_dislike", 2873949, 1568),
    ("filled/ticket_diagonal", 2875517, 1541),
    ("filled/ticket_horizontal", 2877058, 913),
    ("filled/time_and_weather", 2877971, 2799),
    ("filled/time_picker", 2880770, 2274),
    ("filled/timeline", 2883044, 1345),
    ("filled/timer", 2884389, 929),
    ("filled/timer_10", 2885318, 1760),
    ("filled/timer_2", 2887078, 1583),
    ("filled/timer_3", 2888661, 3146),
    ("filled/timer_off", 2891807, 1391),
    ("filled/toggle_left", 2893198, 398),
    ("filled/toggle_multiple", 2893596, 686),
    ("filled/toggle_right", 2894282, 406),
    ("filled/toolbox", 2894688, 980),
    ("filled/tooltip_quote", 2895668, 1444),
    ("filled/tooltip_quote_off", 2897112, 1539),
    ("filled/top_speed", 2898651, 1853),
    ("filled/translate", 2900504, 3528),
    ("filled/translate_auto", 2904032, 4319),
    ("filled/translate_off", 2908351, 3346),
    ("filled/transmission", 2911697, 1027),
    ("filled/transparency_square", 2912724, 508),
    ("filled/tray_item_add", 2913232, 1154),
    ("filled/tray_item_remove", 2914386, 1165),
    ("filled/tree_deciduous", 2915551, 807),
    ("filled/triangle", 2916358, 318),
    ("filled/triangle_down", 2916676, 310),
    ("filled/trophy", 2916986, 1133),
    ("filled/trophy_lock", 2918119, 1587),
    ("filled/trophy_off", 2919706, 1471),
    ("filled/tv", 2921177, 426),
    ("filled/tv_usb", 2921603, 863),
    ("filled/umbrella", 2922466, 1686),
    ("filled/uninstall_app", 2924152, 1164),
    ("filled/usb", 2925316, 1206),
    ("filled/usb_off", 2926522, 1554),
    ("filled/usb_plug", 2928076, 920),
    ("filled/usb_stick", 2928996, 627),
    ("filled/vault", 2929623, 1384),
    ("filled/vehicle_bicycle", 2931007, 1351),
    ("filled/vehicle_bus", 2932358, 1451),
    ("filled/vehicle_cab", 2933809, 1490),
    ("filled/vehicle_cable_car", 2935299, 909),
    ("filled/vehicle_car", 2936208, 1796),
    ("filled/vehicle_car_collision", 2938004, 2133),
    ("filled/vehicle_car_parking", 2940137, 1683),
    ("filled/vehicle_car_profile", 2941820, 1066),
    ("filled/vehicle_car_profile_ltr", 2942886, 1066),
    ("filled/vehicle_car_profile_ltr_clock", 2943952, 1301),
    ("filled/vehicle_car_profile_rtl", 2945253, 1066),
    ("filled/vehicle_motorcycle", 2946319, 1732),
    ("filled/vehicle_ship", 2948051, 3864),
    ("filled/vehicle_subway", 2951915, 1251),
    ("filled/vehicle_subway_clock", 2953166, 1350),
    ("filled/vehicle_tractor", 2954516, 1158),
    ("filled/vehicle_truck", 2955674, 1704),
    ("filled/vehicle_truck_bag", 2957378, 1882),
    ("filled/vehicle_truck_checkmark", 2959260, 1547),
    ("filled/vehicle_truck_cube", 2960807, 2033),
    ("filled/vehicle_truck_profile", 2962840, 1038),
    ("filled/video", 2963878, 435),
    ("filled/video_360", 2964313, 1629),
    ("filled/video_add", 2965942, 1053),
    ("filled/video_background_effect", 2966995, 1311),
    ("filled/video_background_effect_horizontal", 2968306, 1391),
    ("filled/video_bluetooth", 2969697, 1552),
    ("filled/video_chat", 2971249, 1284),
    ("filled/video_clip", 2972533, 454),
    ("filled/video_clip_multiple", 2972987, 672),
    ("filled/video_clip_off", 2973659, 787),
    ("filled/video_clip_optimize", 2974446, 1333),
    ("filled/video_clip_wand", 2975779, 2157),
    ("filled/video_link", 2977936, 1433),
    ("filled/video_multiple", 2979369, 791),
    ("filled/video_off", 2980160, 717),
    ("filled/video_person", 2980877, 839),
    ("filled/video_person_call", 2981716, 1403),
    ("filled/video_person_clock", 2983119, 1076),
    ("filled/video_person_off", 2984195, 1121),
    ("filled/video_person_pulse", 2985316, 1539),
    ("filled/video_person_sparkle", 2986855, 3572),
    ("filled/video_person_sparkle_off", 2990427, 3843),
    ("filled/video_person_star", 2994270, 1291),
    ("filled/video_person_star_off", 2995561, 1810),
    ("filled/video_play_pause", 2997371, 650),
    ("filled/video_prohibited", 2998021, 924),
    ("filled/video_security", 2998945, 687),
    ("filled/video_settings", 2999632, 1583),
    ("filled/video_short", 3001215, 468),
    ("filled/video_short_multiple", 3001683, 780),
    ("filled/video_switch", 3002463, 2198),
    ("filled/video_usb", 3004661, 852),
    ("filled/view_desktop", 3005513, 1095),
    ("filled/view_desktop_mobile", 3006608, 802),
    ("filled/vip", 3007410, 1130),
    ("filled/virtual_network", 3008540, 1350),
    ("filled/voicemail", 3009890, 945),
    ("filled/voicemail_shield", 3010835, 1476),
    ("filled/vote", 3012311, 1303),
    ("filled/walkie_talkie", 3013614, 812),
    ("filled/wallet", 3014426, 615),
    ("filled/wallet_credit_card", 3015041, 875),
    ("filled/wallpaper", 3015916, 1120),
    ("filled/wand", 3017036, 1966),
    ("filled/warning", 3019002, 734),
    ("filled/warning_lock_open", 3019736, 1578),
    ("filled/washer", 3021314, 1009),
    ("filled/water", 3022323, 5275),
    ("filled/weather_blowing_snow", 3027598, 1787),
    ("filled/weather_cloudy", 3029385, 826),
    ("filled/weather_drizzle", 3030211, 1562),
    ("filled/weather_duststorm", 3031773, 2167),
    ("filled/weather_fog", 3033940, 1005),
    ("filled/weather_hail_day", 3034945, 2349),
    ("filled/weather_hail_night", 3037294, 1390),
    ("filled/weather_haze", 3038684, 3302),
    ("filled/weather_humidity", 3041986, 888),
    ("filled/weather_moon", 3042874, 530),
    ("filled/weather_moon_off", 3043404, 791),
    ("filled/weather_partly_cloudy_day", 3044195, 1875),
    ("filled/weather_partly_cloudy_night", 3046070, 1015),
    ("filled/weather_rain", 3047085, 937),
    ("filled/weather_rain_showers_day", 3048022, 2328),
    ("filled/weather_rain_showers_night", 3050350, 1443),
    ("filled/weather_rain_snow", 3051793, 1433),
    ("filled/weather_snow", 3053226, 1517),
    ("filled/weather_snow_shower_day", 3054743, 2894),
    ("filled/weather_snow_shower_night", 3057637, 2021),
    ("filled/weather_snowflake", 3059658, 1414),
    ("filled/weather_squalls", 3061072, 1395),
    ("filled/weather_sunny", 3062467, 1799),
    ("filled/weather_sunny_high", 3064266, 2958),
    ("filled/weather_sunny_low", 3067224, 1351),
    ("filled/weather_thunderstorm", 3068575, 1446),
    ("filled/web_asset", 3070021, 430),
    ("filled/wheelchair_access", 3070451, 1065),
    ("filled/whiteboard", 3071516, 1763),
    ("filled/whiteboard_off", 3073279, 1911),
    ("filled/wifi_1", 3075190, 1816),
    ("filled/wifi_2", 3077006, 1320),
    ("filled/wifi_3", 3078326, 828),
    ("filled/wifi_4", 3079154, 339),
    ("filled/wifi_lock", 3079493, 2144),
    ("filled/wifi_off", 3081637, 2100),
    ("filled/wifi_warning", 3083737, 2168),
    ("filled/window", 3085905, 382),
    ("filled/window_ad", 3086287, 569),
    ("filled/window_apps", 3086856, 855),
    ("filled/window_arrow_up", 3087711, 905),
    ("filled/window_brush", 3088616, 1757),
    ("filled/window_database", 3090373, 1319),
    ("filled/window_dev_tools", 3091692, 1570),
    ("filled/window_fingerprint", 3093262, 1845),
    ("filled/window_multiple", 3095107, 685),
    ("filled/window_multiple_off", 3095792, 1212),
    ("filled/window_new", 3097004, 867),
    ("filled/window_new_rotate_180", 3097871, 868),
    ("filled/window_shield", 3098739, 785),
    ("filled/window_text", 3099524, 1151),
    ("filled/window_wrench", 3100675, 1310),
    ("filled/work_iq", 3101985, 1919),
    ("filled/wrench", 3103904, 849),
    ("filled/wrench_screwdriver", 3104753, 1123),
    ("filled/wrench_settings", 3105876, 1976),
    ("filled/xbox_console", 3107852, 483),
    ("filled/xbox_controller", 3108335, 1219),
    ("filled/xbox_controller_error", 3109554, 1668),
    ("filled/xray", 3111222, 1402),
    ("filled/zoom_fit", 3112624, 1765),
    ("filled/zoom_in", 3114389, 756),
    ("filled/zoom_out", 3115145, 585),
    ("regular/access_time", 3115730, 1862),
    ("regular/accessibility", 3117592, 1947),
    ("regular/accessibility_checkmark", 3119539, 2261),
    ("regular/accessibility_error", 3121800, 2317),
    ("regular/accessibility_more", 3124117, 2452),
    ("regular/accessibility_question_mark", 3126569, 2692),
    ("regular/add", 3129261, 465),
    ("regular/add_circle", 3129726, 700),
    ("regular/add_square", 3130426, 764),
    ("regular/add_square_multiple", 3131190, 980),
    ("regular/add_starburst", 3132170, 3011),
    ("regular/add_subtract_circle", 3135181, 975),
    ("regular/agents", 3136156, 1170),
    ("regular/agents_add", 3137326, 1606),
    ("regular/agents_person", 3138932, 1346),
    ("regular/agents_sync", 3140278, 2029),
    ("regular/airplane", 3142307, 1930),
    ("regular/airplane_landing", 3144237, 1508),
    ("regular/airplane_take_off", 3145745, 1975),
    ("regular/album", 3147720, 697),
    ("regular/album_add", 3148417, 1338),
    ("regular/album_subtract", 3149755, 1114),
    ("regular/alert", 3150869, 977),
    ("regular/alert_badge", 3151846, 1581),
    ("regular/alert_off", 3153427, 1373),
    ("regular/alert_on", 3154800, 1813),
    ("regular/alert_snooze", 3156613, 1612),
    ("regular/alert_urgent", 3158225, 1653),
    ("regular/align_bottom", 3159878, 946),
    ("regular/align_center_horizontal", 3160824, 955),
    ("regular/align_center_vertical", 3161779, 955),
    ("regular/align_left", 3162734, 941),
    ("regular/align_right", 3163675, 946),
    ("regular/align_space_evenly_horizontal", 3164621, 1071),
    ("regular/align_space_evenly_vertical", 3165692, 1045),
    ("regular/align_straighten", 3166737, 1369),
    ("regular/align_top", 3168106, 943),
    ("regular/animal_cat", 3169049, 1860),
    ("regular/animal_dog", 3170909, 3345),
    ("regular/animal_paw_print", 3174254, 1728),
    ("regular/animal_rabbit", 3175982, 2598),
    ("regular/animal_turtle", 3178580, 2320),
    ("regular/app_folder", 3180900, 2053),
    ("regular/app_generic", 3182953, 959),
    ("regular/app_recent", 3183912, 1130),
    ("regular/app_store", 3185042, 1472),
    ("regular/app_title", 3186514, 653),
    ("regular/approvals_app", 3187167, 1160),
    ("regular/apps", 3188327, 1216),
    ("regular/apps_add_in", 3189543, 1094),
    ("regular/apps_add_in_off", 3190637, 1410),
    ("regular/apps_list", 3192047, 2093),
    ("regular/apps_list_detail", 3194140, 1369),
    ("regular/archive", 3195509, 786),
    ("regular/archive_arrow_back", 3196295, 1413),
    ("regular/archive_clock", 3197708, 1183),
    ("regular/archive_multiple", 3198891, 1023),
    ("regular/archive_settings", 3199914, 1891),
    ("regular/arrow_autofit_content", 3201805, 1469),
    ("regular/arrow_autofit_down", 3203274, 842),
    ("regular/arrow_autofit_height", 3204116, 1347),
    ("regular/arrow_autofit_height_dotted", 3205463, 1620),
    ("regular/arrow_autofit_height_in", 3207083, 1212),
    ("regular/arrow_autofit_up", 3208295, 864),
    ("regular/arrow_autofit_width", 3209159, 1306),
    ("regular/arrow_autofit_width_dotted", 3210465, 1804),
    ("regular/arrow_between_down", 3212269, 1102),
    ("regular/arrow_bidirectional_left_right", 3213371, 767),
    ("regular/arrow_bidirectional_up_down", 3214138, 815),
    ("regular/arrow_bounce", 3214953, 614),
    ("regular/arrow_circle_down", 3215567, 995),
    ("regular/arrow_circle_down_double", 3216562, 1535),
    ("regular/arrow_circle_down_right", 3218097, 697),
    ("regular/arrow_circle_down_split", 3218794, 1680),
    ("regular/arrow_circle_left", 3220474, 924),
    ("regular/arrow_circle_right", 3221398, 1018),
    ("regular/arrow_circle_up", 3222416, 999),
    ("regular/arrow_circle_up_left", 3223415, 695),
    ("regular/arrow_circle_up_right", 3224110, 694),
    ("regular/arrow_circle_up_sparkle", 3224804, 3766),
    ("regular/arrow_clockwise", 3228570, 734),
    ("regular/arrow_clockwise_dashes", 3229304, 2325),
    ("regular/arrow_clockwise_dashes_settings", 3231629, 2797),
    ("regular/arrow_collapse_all", 3234426, 832),
    ("regular/arrow_counterclockwise", 3235258, 721),
    ("regular/arrow_counterclockwise_dashes", 3235979, 2373),
    ("regular/arrow_counterclockwise_info", 3238352, 1244),
    ("regular/arrow_curve_down_left", 3239596, 835),
    ("regular/arrow_down", 3240431, 666),
    ("regular/arrow_down_exclamation", 3241097, 1484),
    ("regular/arrow_down_left", 3242581, 551),
    ("regular/arrow_down_right", 3243132, 550),
    ("regular/arrow_download", 3243682, 896),
    ("regular/arrow_download_off", 3244578, 1266),
    ("regular/arrow_enter_left", 3245844, 707),
    ("regular/arrow_enter_up", 3246551, 731),
    ("regular/arrow_exit", 3247282, 818),
    ("regular/arrow_expand", 3248100, 1659),
    ("regular/arrow_expand_all", 3249759, 828),
    ("regular/arrow_export", 3250587, 943),
    ("regular/arrow_export_ltr", 3251530, 943),
    ("regular/arrow_export_rtl", 3252473, 950),
    ("regular/arrow_export_up", 3253423, 684),
    ("regular/arrow_fit", 3254107, 926),
    ("regular/arrow_fit_in", 3255033, 921),
    ("regular/arrow_flow_diagonal_up_right", 3255954, 641),
    ("regular/arrow_flow_square_multiple", 3256595, 1567),
    ("regular/arrow_flow_up_right", 3258162, 899),
    ("regular/arrow_flow_up_right_rectangle_multiple", 3259061, 1239),
    ("regular/arrow_forward", 3260300, 603),
    ("regular/arrow_forward_down_lightning", 3260903, 1051),
    ("regular/arrow_forward_down_person", 3261954, 1026),
    ("regular/arrow_hook_down_left", 3262980, 832),
    ("regular/arrow_hook_down_right", 3263812, 732),
    ("regular/arrow_hook_up_left", 3264544, 839),
    ("regular/arrow_hook_up_right", 3265383, 731),
    ("regular/arrow_import", 3266114, 918),
    ("regular/arrow_left", 3267032, 685),
    ("regular/arrow_maximize", 3267717, 529),
    ("regular/arrow_maximize_top_left_bottom_right", 3268246, 529),
    ("regular/arrow_maximize_vertical", 3268775, 1071),
    ("regular/arrow_minimize", 3269846, 771),
    ("regular/arrow_minimize_top_left_bottom_right", 3270617, 763),
    ("regular/arrow_minimize_vertical", 3271380, 1120),
    ("regular/arrow_move", 3272500, 1854),
    ("regular/arrow_next", 3274354, 679),
    ("regular/arrow_outline_down_left", 3275033, 947),
    ("regular/arrow_outline_up_right", 3275980, 943),
    ("regular/arrow_paragraph", 3276923, 982),
    ("regular/arrow_previous", 3277905, 671),
    ("regular/arrow_redo", 3278576, 832),
    ("regular/arrow_repeat_1", 3279408, 2249),
    ("regular/arrow_repeat_all", 3281657, 1607),
    ("regular/arrow_repeat_all_off", 3283264, 2014),
    ("regular/arrow_reply", 3285278, 610),
    ("regular/arrow_reply_all", 3285888, 929),
    ("regular/arrow_reply_down", 3286817, 595),
    ("regular/arrow_reset", 3287412, 723),
    ("regular/arrow_right", 3288135, 665),
    ("regular/arrow_rotate_clockwise", 3288800, 980),
    ("regular/arrow_rotate_counterclockwise", 3289780, 971),
    ("regular/arrow_routing", 3290751, 899),
    ("regular/arrow_routing_rectangle_multiple", 3291650, 1239),
    ("regular/arrow_shuffle", 3292889, 1661),
    ("regular/arrow_shuffle_off", 3294550, 1732),
    ("regular/arrow_sort", 3296282, 1177),
    ("regular/arrow_sort_down", 3297459, 672),
    ("regular/arrow_sort_down_lines", 3298131, 950),
    ("regular/arrow_sort_up", 3299081, 704),
    ("regular/arrow_sort_up_lines", 3299785, 971),
    ("regular/arrow_split", 3300756, 1043),
    ("regular/arrow_square_down", 3301799, 979),
    ("regular/arrow_square_up_right", 3302778, 754),
    ("regular/arrow_step_in", 3303532, 780),
    ("regular/arrow_step_in_diagonal_down_left", 3304312, 699),
    ("regular/arrow_step_in_left", 3305011, 778),
    ("regular/arrow_step_in_right", 3305789, 791),
    ("regular/arrow_step_out", 3306580, 798),
    ("regular/arrow_swap", 3307378, 1259),
    ("regular/arrow_sync", 3308637, 1336),
    ("regular/arrow_sync_checkmark", 3309973, 1888),
    ("regular/arrow_sync_circle", 3311861, 1278),
    ("regular/arrow_sync_dismiss", 3313139, 1981),
    ("regular/arrow_trending", 3315120, 943),
    ("regular/arrow_trending_checkmark", 3316063, 1111),
    ("regular/arrow_trending_down", 3317174, 974),
    ("regular/arrow_trending_lines", 3318148, 1528),
    ("regular/arrow_trending_settings", 3319676, 1743),
    ("regular/arrow_trending_sparkle", 3321419, 3207),
    ("regular/arrow_trending_text", 3324626, 1073),
    ("regular/arrow_trending_wrench", 3325699, 1212),
    ("regular/arrow_turn_bidirectional_down_right", 3326911, 858),
    ("regular/arrow_turn_right", 3327769, 630),
    ("regular/arrow_undo", 3328399, 793),
    ("regular/arrow_up", 3329192, 668),
    ("regular/arrow_up_exclamation", 3329860, 1492),
    ("regular/arrow_up_left", 3331352, 492),
    ("regular/arrow_up_right", 3331844, 491),
    ("regular/arrow_up_right_dashes", 3332335, 1194),
    ("regular/arrow_up_square_settings", 3333529, 2123),
    ("regular/arrow_upload", 3335652, 868),
    ("regular/arrows_bidirectional", 3336520, 976),
    ("regular/attach", 3337496, 1050),
    ("regular/attach_arrow_right", 3338546, 1809),
    ("regular/attach_text", 3340355, 1423),
    ("regular/auto_fit_height", 3341778, 1296),
    ("regular/auto_fit_width", 3343074, 1312),
    ("regular/autocorrect", 3344386, 1130),
    ("regular/autopilot", 3345516, 1176),
    ("regular/autopilot_face", 3346692, 2506),
    ("regular/autosum", 3349198, 588),
    ("regular/backpack", 3349786, 1122),
    ("regular/backpack_add", 3350908, 1778),
    ("regular/backspace", 3352686, 1425),
    ("regular/badge", 3354111, 723),
    ("regular/balloon", 3354834, 1126),
    ("regular/barcode_scanner", 3355960, 1576),
    ("regular/barcode_scanner_add", 3357536, 1865),
    ("regular/barcode_scanner_dismiss", 3359401, 1972),
    ("regular/battery_0", 3361373, 736),
    ("regular/battery_1", 3362109, 1053),
    ("regular/battery_10", 3363162, 1041),
    ("regular/battery_2", 3364203, 1053),
    ("regular/battery_3", 3365256, 1008),
    ("regular/battery_4", 3366264, 998),
    ("regular/battery_5", 3367262, 982),
    ("regular/battery_6", 3368244, 982),
    ("regular/battery_7", 3369226, 1040),
    ("regular/battery_8", 3370266, 1040),
    ("regular/battery_9", 3371306, 1040),
    ("regular/battery_charge", 3372346, 1142),
    ("regular/battery_checkmark", 3373488, 1160),
    ("regular/battery_saver", 3374648, 1886),
    ("regular/battery_warning", 3376534, 1428),
    ("regular/beach", 3377962, 2214),
    ("regular/beaker", 3380176, 822),
    ("regular/beaker_add", 3380998, 1462),
    ("regular/beaker_dismiss", 3382460, 1811),
    ("regular/beaker_edit", 3384271, 1122),
    ("regular/bed", 3385393, 1014),
    ("regular/bench", 3386407, 759),
    ("regular/bin_full", 3387166, 942),
    ("regular/bin_recycle", 3388108, 1842),
    ("regular/bin_recycle_full", 3389950, 1925),
    ("regular/binder_triangle", 3391875, 1470),
    ("regular/bluetooth", 3393345, 927),
    ("regular/bluetooth_connected", 3394272, 1160),
    ("regular/bluetooth_disabled", 3395432, 997),
    ("regular/bluetooth_searching", 3396429, 1660),
    ("regular/blur", 3398089, 672),
    ("regular/board", 3398761, 524),
    ("regular/board_heart", 3399285, 1408),
    ("regular/board_split", 3400693, 558),
    ("regular/book", 3401251, 619),
    ("regular/book_add", 3401870, 1193),
    ("regular/book_arrow_clockwise", 3403063, 1119),
    ("regular/book_clock", 3404182, 1163),
    ("regular/book_coins", 3405345, 1627),
    ("regular/book_compass", 3406972, 1208),
    ("regular/book_contacts", 3408180, 720),
    ("regular/book_database", 3408900, 1323),
    ("regular/book_exclamation_mark", 3410223, 801),
    ("regular/book_globe", 3411024, 2309),
    ("regular/book_information", 3413333, 774),
    ("regular/book_letter", 3414107, 863),
    ("regular/book_number", 3414970, 1848),
    ("regular/book_open", 3416818, 767),
    ("regular/book_open_globe", 3417585, 2123),
    ("regular/book_open_lightbulb", 3419708, 1098),
    ("regular/book_open_microphone", 3420806, 1336),
    ("regular/book_pulse", 3422142, 1014),
    ("regular/book_question_mark", 3423156, 1749),
    ("regular/book_question_mark_rtl", 3424905, 1789),
    ("regular/book_search", 3426694, 1026),
    ("regular/book_star", 3427720, 1291),
    ("regular/book_theta", 3429011, 1006),
    ("regular/book_toolbox", 3430017, 1135),
    ("regular/bookmark", 3431152, 564),
    ("regular/bookmark_add", 3431716, 1243),
    ("regular/bookmark_multiple", 3432959, 975),
    ("regular/bookmark_off", 3433934, 967),
    ("regular/bookmark_search", 3434901, 1130),
    ("regular/border_all", 3436031, 557),
    ("regular/border_bottom", 3436588, 1299),
    ("regular/border_bottom_double", 3437887, 1289),
    ("regular/border_bottom_thick", 3439176, 1226),
    ("regular/border_inside", 3440402, 1944),
    ("regular/border_left", 3442346, 1319),
    ("regular/border_left_right", 3443665, 1036),
    ("regular/border_none", 3444701, 1600),
    ("regular/border_outside", 3446301, 452),
    ("regular/border_outside_thick", 3446753, 372),
    ("regular/border_right", 3447125, 1301),
    ("regular/border_top", 3448426, 1315),
    ("regular/border_top_bottom", 3449741, 1016),
    ("regular/border_top_bottom_double", 3450757, 1004),
    ("regular/border_top_bottom_thick", 3451761, 941),
    ("regular/bot", 3452702, 1874),
    ("regular/bot_add", 3454576, 2311),
    ("regular/bot_sparkle", 3456887, 4738),
    ("regular/bow_tie", 3461625, 2094),
    ("regular/bowl_chopsticks", 3463719, 833),
    ("regular/bowl_salad", 3464552, 2065),
    ("regular/box", 3466617, 998),
    ("regular/box_arrow_left", 3467615, 1858),
    ("regular/box_arrow_up", 3469473, 1861),
    ("regular/box_checkmark", 3471334, 1489),
    ("regular/box_dismiss", 3472823, 1629),
    ("regular/box_edit", 3474452, 1303),
    ("regular/box_multiple", 3475755, 2205),
    ("regular/box_multiple_arrow_left", 3477960, 2571),
    ("regular/box_multiple_arrow_right", 3480531, 2585),
    ("regular/box_multiple_checkmark", 3483116, 2486),
    ("regular/box_multiple_search", 3485602, 2520),
    ("regular/box_search", 3488122, 1372),
    ("regular/box_toolbox", 3489494, 1708),
    ("regular/braces", 3491202, 1236),
    ("regular/braces_variable", 3492438, 1739),
    ("regular/brain", 3494177, 1950),
    ("regular/brain_circuit", 3496127, 2699),
    ("regular/brain_sparkle", 3498826, 4108),
    ("regular/branch", 3502934, 1080),
    ("regular/branch_compare", 3504014, 1471),
    ("regular/branch_fork", 3505485, 1041),
    ("regular/branch_fork_hint", 3506526, 2399),
    ("regular/branch_fork_link", 3508925, 2001),
    ("regular/breakout_room", 3510926, 888),
    ("regular/briefcase", 3511814, 933),
    ("regular/briefcase_medical", 3512747, 1027),
    ("regular/briefcase_off", 3513774, 1270),
    ("regular/briefcase_person", 3515044, 1221),
    ("regular/briefcase_search", 3516265, 1363),
    ("regular/brightness_high", 3517628, 1930),
    ("regular/brightness_low", 3519558, 1978),
    ("regular/broad_activity_feed", 3521536, 1351),
    ("regular/broom", 3522887, 880),
    ("regular/bug", 3523767, 2172),
    ("regular/building", 3525939, 1584),
    ("regular/building_bank", 3527523, 1071),
    ("regular/building_bank_link", 3528594, 2209),
    ("regular/building_bank_toolbox", 3530803, 1724),
    ("regular/building_cloud", 3532527, 2031),
    ("regular/building_desktop", 3534558, 1885),
    ("regular/building_factory", 3536443, 1339),
    ("regular/building_government", 3537782, 1624),
    ("regular/building_government_search", 3539406, 2100),
    ("regular/building_home", 3541506, 1963),
    ("regular/building_lighthouse", 3543469, 1758),
    ("regular/building_mosque", 3545227, 1973),
    ("regular/building_multiple", 3547200, 1899),
    ("regular/building_people", 3549099, 1819),
    ("regular/building_retail", 3550918, 970),
    ("regular/building_retail_money", 3551888, 1507),
    ("regular/building_retail_more", 3553395, 1121),
    ("regular/building_retail_shield", 3554516, 1339),
    ("regular/building_retail_toolbox", 3555855, 1509),
    ("regular/building_shop", 3557364, 2835),
    ("regular/building_skyscraper", 3560199, 1955),
    ("regular/building_swap", 3562154, 1956),
    ("regular/building_townhouse", 3564110, 2015),
    ("regular/calculator", 3566125, 1583),
    ("regular/calculator_arrow_clockwise", 3567708, 1776),
    ("regular/calculator_multiple", 3569484, 2156),
    ("regular/calendar", 3571640, 1203),
    ("regular/calendar_3_day", 3572843, 998),
    ("regular/calendar_add", 3573841, 1251),
    ("regular/calendar_agenda", 3575092, 1003),
    ("regular/calendar_agenda_clock", 3576095, 1251),
    ("regular/calendar_arrow_counterclockwise", 3577346, 1845),
    ("regular/calendar_arrow_down", 3579191, 999),
    ("regular/calendar_arrow_repeat_all", 3580190, 1724),
    ("regular/calendar_arrow_right", 3581914, 968),
    ("regular/calendar_assistant", 3582882, 951),
    ("regular/calendar_cancel", 3583833, 1165),
    ("regular/calendar_chat", 3584998, 1430),
    ("regular/calendar_checkmark", 3586428, 936),
    ("regular/calendar_checkmark_center", 3587364, 809),
    ("regular/calendar_checkmark_sparkle", 3588173, 3553),
    ("regular/calendar_clock", 3591726, 797),
    ("regular/calendar_data_bar", 3592523, 895),
    ("regular/calendar_date", 3593418, 1686),
    ("regular/calendar_day", 3595104, 826),
    ("regular/calendar_edit", 3595930, 1669),
    ("regular/calendar_empty", 3597599, 475),
    ("regular/calendar_error", 3598074, 938),
    ("regular/calendar_eye", 3599012, 879),
    ("regular/calendar_link", 3599891, 1450),
    ("regular/calendar_lock", 3601341, 885),
    ("regular/calendar_ltr", 3602226, 1203),
    ("regular/calendar_month", 3603429, 1160),
    ("regular/calendar_multiple", 3604589, 727),
    ("regular/calendar_note", 3605316, 808),
    ("regular/calendar_person", 3606124, 815),
    ("regular/calendar_play", 3606939, 1482),
    ("regular/calendar_question_mark", 3608421, 1481),
    ("regular/calendar_record", 3609902, 902),
    ("regular/calendar_reply", 3610804, 1081),
    ("regular/calendar_rtl", 3611885, 1209),
    ("regular/calendar_settings", 3613094, 1561),
    ("regular/calendar_shield", 3614655, 1200),
    ("regular/calendar_sparkle", 3615855, 3173),
    ("regular/calendar_star", 3619028, 1120),
    ("regular/calendar_sync", 3620148, 1473),
    ("regular/calendar_template", 3621621, 1031),
    ("regular/calendar_today", 3622652, 1109),
    ("regular/calendar_toolbox", 3623761, 1112),
    ("regular/calendar_video", 3624873, 1107),
    ("regular/calendar_week_numbers", 3625980, 1071),
    ("regular/calendar_week_start", 3627051, 627),
    ("regular/calendar_work_week", 3627678, 627),
    ("regular/call", 3628305, 1449),
    ("regular/call_add", 3629754, 2103),
    ("regular/call_checkmark", 3631857, 1807),
    ("regular/call_chevron_down", 3633664, 1760),
    ("regular/call_dismiss", 3635424, 2004),
    ("regular/call_end", 3637428, 1486),
    ("regular/call_forward", 3638914, 2056),
    ("regular/call_inbound", 3640970, 2157),
    ("regular/call_missed", 3643127, 2134),
    ("regular/call_outbound", 3645261, 2184),
    ("regular/call_park", 3647445, 1965),
    ("regular/call_pause", 3649410, 1828),
    ("regular/call_prohibited", 3651238, 1914),
    ("regular/call_rectangle_landscape", 3653152, 1245),
    ("regular/call_square", 3654397, 1245),
    ("regular/call_transfer", 3655642, 2278),
    ("regular/call_warning", 3657920, 2103),
    ("regular/calligraphy_pen", 3660023, 994),
    ("regular/camera", 3661017, 1262),
    ("regular/camera_add", 3662279, 2239),
    ("regular/camera_arrow_up", 3664518, 1783),
    ("regular/camera_dome", 3666301, 988),
    ("regular/camera_off", 3667289, 1570),
    ("regular/camera_sparkles", 3668859, 3660),
    ("regular/camera_switch", 3672519, 2976),
    ("regular/card_ui", 3675495, 853),
    ("regular/card_ui_info", 3676348, 1366),
    ("regular/card_ui_portrait_flip", 3677714, 1672),
    ("regular/caret_down", 3679386, 407),
    ("regular/caret_down_right", 3679793, 418),
    ("regular/caret_left", 3680211, 422),
    ("regular/caret_right", 3680633, 418),
    ("regular/caret_up", 3681051, 435),
    ("regular/cart", 3681486, 1376),
    ("regular/cast", 3682862, 1231),
    ("regular/cast_multiple", 3684093, 1488),
    ("regular/catch_up", 3685581, 981),
    ("regular/cellular_3g", 3686562, 3946),
    ("regular/cellular_4g", 3690508, 3284),
    ("regular/cellular_5g", 3693792, 3424),
    ("regular/cellular_data_1", 3697216, 1172),
    ("regular/cellular_data_2", 3698388, 897),
    ("regular/cellular_data_3", 3699285, 711),
    ("regular/cellular_data_4", 3699996, 519),
    ("regular/cellular_data_5", 3700515, 277),
    ("regular/cellular_off", 3700792, 1269),
    ("regular/cellular_warning", 3702061, 1846),
    ("regular/center_horizontal", 3703907, 744),
    ("regular/center_vertical", 3704651, 742),
    ("regular/certificate", 3705393, 1247),
    ("regular/certificate_off", 3706640, 1448),
    ("regular/channel", 3708088, 1501),
    ("regular/channel_add", 3709589, 1979),
    ("regular/channel_alert", 3711568, 2124),
    ("regular/channel_arrow_left", 3713692, 2223),
    ("regular/channel_arrow_right", 3715915, 1878),
    ("regular/channel_dismiss", 3717793, 2439),
    ("regular/channel_share", 3720232, 1296),
    ("regular/channel_subtract", 3721528, 1749),
    ("regular/chart_multiple", 3723277, 1514),
    ("regular/chart_person", 3724791, 1380),
    ("regular/chat", 3726171, 1101),
    ("regular/chat_add", 3727272, 992),
    ("regular/chat_arrow_back_down", 3728264, 1369),
    ("regular/chat_bubbles_question", 3729633, 2706),
    ("regular/chat_checkmark", 3732339, 1029),
    ("regular/chat_cursor", 3733368, 1054),
    ("regular/chat_dismiss", 3734422, 1179),
    ("regular/chat_empty", 3735601, 669),
    ("regular/chat_help", 3736270, 1328),
    ("regular/chat_hint_half", 3737598, 2277),
    ("regular/chat_history", 3739875, 1226),
    ("regular/chat_lock", 3741101, 1253),
    ("regular/chat_multiple", 3742354, 1709),
    ("regular/chat_multiple_checkmark", 3744063, 2074),
    ("regular/chat_multiple_heart", 3746137, 2020),
    ("regular/chat_multiple_minus", 3748157, 1867),
    ("regular/chat_multiple_person", 3750024, 2002),
    ("regular/chat_off", 3752026, 1665),
    ("regular/chat_settings", 3753691, 1805),
    ("regular/chat_sparkle", 3755496, 3486),
    ("regular/chat_video", 3758982, 927),
    ("regular/chat_warning", 3759909, 997),
    ("regular/check", 3760906, 1029),
    ("regular/checkbox_1", 3761935, 1267),
    ("regular/checkbox_2", 3763202, 1918),
    ("regular/checkbox_arrow_right", 3765120, 1285),
    ("regular/checkbox_checked", 3766405, 761),
    ("regular/checkbox_indeterminate", 3767166, 594),
    ("regular/checkbox_person", 3767760, 1102),
    ("regular/checkbox_unchecked", 3768862, 448),
    ("regular/checkbox_warning", 3769310, 1411),
    ("regular/checkmark", 3770721, 451),
    ("regular/checkmark_circle", 3771172, 777),
    ("regular/checkmark_circle_hint", 3771949, 3155),
    ("regular/checkmark_circle_sparkle", 3775104, 3576),
    ("regular/checkmark_circle_square", 3778680, 1380),
    ("regular/checkmark_circle_warning", 3780060, 1552),
    ("regular/checkmark_lock", 3781612, 1580),
    ("regular/checkmark_square", 3783192, 767),
    ("regular/checkmark_starburst", 3783959, 3237),
    ("regular/checkmark_underline_circle", 3787196, 897),
    ("regular/chess", 3788093, 3288),
    ("regular/chevron_circle_down", 3791381, 700),
    ("regular/chevron_circle_left", 3792081, 702),
    ("regular/chevron_circle_right", 3792783, 700),
    ("regular/chevron_circle_up", 3793483, 702),
    ("regular/chevron_down", 3794185, 450),
    ("regular/chevron_down_up", 3794635, 766),
    ("regular/chevron_left", 3795401, 450),
    ("regular/chevron_right", 3795851, 450),
    ("regular/chevron_up", 3796301, 450),
    ("regular/chevron_up_down", 3796751, 815),
    ("regular/circle", 3797566, 384),
    ("regular/circle_edit", 3797950, 894),
    ("regular/circle_half_fill", 3798844, 322),
    ("regular/circle_highlight", 3799166, 1426),
    ("regular/circle_hint", 3800592, 2871),
    ("regular/circle_hint_cursor", 3803463, 2831),
    ("regular/circle_hint_dismiss", 3806294, 2982),
    ("regular/circle_hint_half_vertical", 3809276, 2037),
    ("regular/circle_image", 3811313, 1114),
    ("regular/circle_line", 3812427, 449),
    ("regular/circle_multiple_concentric", 3812876, 634),
    ("regular/circle_multiple_concentric_dashes", 3813510, 3009),
    ("regular/circle_multiple_hint_checkmark", 3816519, 2413),
    ("regular/circle_off", 3818932, 887),
    ("regular/circle_shadow", 3819819, 1423),
    ("regular/circle_small", 3821242, 384),
    ("regular/circle_sparkle", 3821626, 3161),
    ("regular/city", 3824787, 1153),
    ("regular/class", 3825940, 887),
    ("regular/classification", 3826827, 1522),
    ("regular/clear_formatting", 3828349, 1875),
    ("regular/clipboard", 3830224, 786),
    ("regular/clipboard_3_day", 3831010, 1330),
    ("regular/clipboard_arrow_right", 3832340, 1446),
    ("regular/clipboard_brush", 3833786, 2109),
    ("regular/clipboard_chat_empty", 3835895, 1541),
    ("regular/clipboard_checkmark", 3837436, 1383),
    ("regular/clipboard_clock", 3838819, 1563),
    ("regular/clipboard_code", 3840382, 2040),
    ("regular/clipboard_data_bar", 3842422, 1339),
    ("regular/clipboard_day", 3843761, 1391),
    ("regular/clipboard_error", 3845152, 1385),
    ("regular/clipboard_heart", 3846537, 1215),
    ("regular/clipboard_image", 3847752, 1395),
    ("regular/clipboard_letter", 3849147, 1456),
    ("regular/clipboard_link", 3850603, 1715),
    ("regular/clipboard_markdown", 3852318, 1676),
    ("regular/clipboard_math_formula", 3853994, 2126),
    ("regular/clipboard_month", 3856120, 1653),
    ("regular/clipboard_more", 3857773, 1268),
    ("regular/clipboard_number_123", 3859041, 3029),
    ("regular/clipboard_off", 3862070, 1173),
    ("regular/clipboard_paste", 3863243, 1624),
    ("regular/clipboard_pulse", 3864867, 1613),
    ("regular/clipboard_search", 3866480, 1348),
    ("regular/clipboard_settings", 3867828, 2010),
    ("regular/clipboard_task", 3869838, 1248),
    ("regular/clipboard_task_add", 3871086, 1848),
    ("regular/clipboard_task_list_ltr", 3872934, 1923),
    ("regular/clipboard_task_list_rtl", 3874857, 1808),
    ("regular/clipboard_text_edit", 3876665, 1679),
    ("regular/clipboard_text_ltr", 3878344, 1390),
    ("regular/clipboard_text_rtl", 3879734, 1430),
    ("regular/clock", 3881164, 638),
    ("regular/clock_alarm", 3881802, 1605),
    ("regular/clock_arrow_download", 3883407, 1406),
    ("regular/clock_bill", 3884813, 1286),
    ("regular/clock_dismiss", 3886099, 1459),
    ("regular/clock_lock", 3887558, 1199),
    ("regular/clock_pause", 3888757, 1220),
    ("regular/clock_sparkle", 3889977, 3589),
    ("regular/clock_toolbox", 3893566, 1381),
    ("regular/clock_warning", 3894947, 1375),
    ("regular/closed_caption", 3896322, 1233),
    ("regular/closed_caption_off", 3897555, 1392),
    ("regular/clothes_hanger", 3898947, 1200),
    ("regular/cloud", 3900147, 693),
    ("regular/cloud_add", 3900840, 1321),
    ("regular/cloud_archive", 3902161, 1028),
    ("regular/cloud_arrow_down", 3903189, 1280),
    ("regular/cloud_arrow_right", 3904469, 1289),
    ("regular/cloud_arrow_up", 3905758, 1280),
    ("regular/cloud_beaker", 3907038, 1025),
    ("regular/cloud_bidirectional", 3908063, 1319),
    ("regular/cloud_checkmark", 3909382, 1217),
    ("regular/cloud_cube", 3910599, 1278),
    ("regular/cloud_desktop", 3911877, 1075),
    ("regular/cloud_dismiss", 3912952, 1416),
    ("regular/cloud_edit", 3914368, 1052),
    ("regular/cloud_error", 3915420, 1219),
    ("regular/cloud_flow", 3916639, 1594),
    ("regular/cloud_link", 3918233, 1684),
    ("regular/cloud_off", 3919917, 1144),
    ("regular/cloud_swap", 3921061, 1385),
    ("regular/cloud_sync", 3922446, 1756),
    ("regular/cloud_words", 3924202, 1155),
    ("regular/clover", 3925357, 1222),
    ("regular/code", 3926579, 1001),
    ("regular/code_block", 3927580, 1080),
    ("regular/code_block_edit", 3928660, 1428),
    ("regular/code_circle", 3930088, 1311),
    ("regular/code_off", 3931399, 1223),
    ("regular/coin_multiple", 3932622, 1927),
    ("regular/coin_stack", 3934549, 1927),
    ("regular/collections", 3936476, 1530),
    ("regular/collections_add", 3938006, 1980),
    ("regular/collections_empty", 3939986, 1151),
    ("regular/color", 3941137, 2149),
    ("regular/color_background", 3943286, 2123),
    ("regular/color_background_accent", 3945409, 718),
    ("regular/color_fill", 3946127, 2164),
    ("regular/color_fill_accent", 3948291, 427),
    ("regular/color_line", 3948718, 1219),
    ("regular/color_line_accent", 3949937, 473),
    ("regular/color_off", 3950410, 2553),
    ("regular/column", 3952963, 1066),
    ("regular/column_edit", 3954029, 1291),
    ("regular/column_triple", 3955320, 1071),
    ("regular/column_triple_edit", 3956391, 1278),
    ("regular/comma", 3957669, 560),
    ("regular/comment", 3958229, 622),
    ("regular/comment_add", 3958851, 1221),
    ("regular/comment_arrow_left", 3960072, 1124),
    ("regular/comment_arrow_right", 3961196, 1127),
    ("regular/comment_badge", 3962323, 719),
    ("regular/comment_checkmark", 3963042, 1066),
    ("regular/comment_dismiss", 3964108, 1263),
    ("regular/comment_edit", 3965371, 944),
    ("regular/comment_error", 3966315, 1052),
    ("regular/comment_lightning", 3967367, 853),
    ("regular/comment_link", 3968220, 1547),
    ("regular/comment_mention", 3969767, 1859),
    ("regular/comment_multiple", 3971626, 805),
    ("regular/comment_multiple_checkmark", 3972431, 1212),
    ("regular/comment_multiple_link", 3973643, 1785),
    ("regular/comment_note", 3975428, 982),
    ("regular/comment_off", 3976410, 976),
    ("regular/comment_quote", 3977386, 1507),
    ("regular/comment_text", 3978893, 1213),
    ("regular/communication", 3980106, 1322),
    ("regular/communication_person", 3981428, 1429),
    ("regular/communication_shield", 3982857, 1712),
    ("regular/compass_northwest", 3984569, 922),
    ("regular/compass_true_north", 3985491, 1271),
    ("regular/component_2_double_tap_swipe_down", 3986762, 1202),
    ("regular/component_2_double_tap_swipe_up", 3987964, 1344),
    ("regular/compose", 3989308, 735),
    ("regular/conference_room", 3990043, 832),
    ("regular/conference_room_sparkle", 3990875, 3476),
    ("regular/connected", 3994351, 1857),
    ("regular/connector", 3996208, 2050),
    ("regular/contact_card", 3998258, 1391),
    ("regular/contact_card_generic", 3999649, 1024),
    ("regular/contact_card_group", 4000673, 1799),
    ("regular/contact_card_ribbon", 4002472, 1588),
    ("regular/content_settings", 4004060, 2190),
    ("regular/content_view", 4006250, 1388),
    ("regular/content_view_gallery", 4007638, 1000),
    ("regular/content_view_gallery_lightning", 4008638, 1295),
    ("regular/contract_down_left", 4009933, 952),
    ("regular/contract_up_right", 4010885, 922),
    ("regular/control_button", 4011807, 1513),
    ("regular/convert_range", 4013320, 1659),
    ("regular/cookies", 4014979, 1600),
    ("regular/copy", 4016579, 706),
    ("regular/copy_add", 4017285, 1306),
    ("regular/copy_arrow_right", 4018591, 1287),
    ("regular/copy_select", 4019878, 1863),
    ("regular/couch", 4021741, 1035),
    ("regular/counter", 4022776, 1362),
    ("regular/cowork", 4024138, 3561),
    ("regular/credit_card_clock", 4027699, 733),
    ("regular/credit_card_person", 4028432, 723),
    ("regular/credit_card_toolbox", 4029155, 1051),
    ("regular/crop", 4030206, 789),
    ("regular/crop_arrow_rotate", 4030995, 1600),
    ("regular/crop_interim", 4032595, 3469),
    ("regular/crop_interim_off", 4036064, 2820),
    ("regular/crop_sparkle", 4038884, 3443),
    ("regular/crown", 4042327, 1371),
    ("regular/crown_subtract", 4043698, 1576),
    ("regular/cube", 4045274, 1205),
    ("regular/cube_checkmark", 4046479, 1564),
    ("regular/cube_multiple", 4048043, 1667),
    ("regular/cube_quick", 4049710, 1743),
    ("regular/cube_sync", 4051453, 2272),
    ("regular/cube_tree", 4053725, 1572),
    ("regular/currency_dollar_euro", 4055297, 2686),
    ("regular/currency_dollar_rupee", 4057983, 2093),
    ("regular/cursor", 4060076, 483),
    ("regular/cursor_click", 4060559, 1256),
    ("regular/cursor_hover", 4061815, 956),
    ("regular/cursor_hover_off", 4062771, 1033),
    ("regular/cut", 4063804, 1278),
    ("regular/dark_theme", 4065082, 327),
    ("regular/data_area", 4065409, 650),
    ("regular/data_bar_horizontal", 4066059, 1315),
    ("regular/data_bar_vertical", 4067374, 1222),
    ("regular/data_bar_vertical_add", 4068596, 1832),
    ("regular/data_bar_vertical_arrow_down", 4070428, 1834),
    ("regular/data_bar_vertical_ascending", 4072262, 1277),
    ("regular/data_bar_vertical_edit", 4073539, 1446),
    ("regular/data_bar_vertical_star", 4074985, 1855),
    ("regular/data_funnel", 4076840, 1422),
    ("regular/data_histogram", 4078262, 589),
    ("regular/data_line", 4078851, 1127),
    ("regular/data_pie", 4079978, 1034),
    ("regular/data_scatter", 4081012, 1102),
    ("regular/data_sunburst", 4082114, 2934),
    ("regular/data_treemap", 4085048, 503),
    ("regular/data_trending", 4085551, 879),
    ("regular/data_usage", 4086430, 1248),
    ("regular/data_usage_checkmark", 4087678, 1689),
    ("regular/data_usage_edit", 4089367, 1551),
    ("regular/data_usage_settings", 4090918, 2265),
    ("regular/data_usage_sparkle", 4093183, 3920),
    ("regular/data_usage_toolbox", 4097103, 2071),
    ("regular/data_waterfall", 4099174, 635),
    ("regular/data_whisker", 4099809, 1437),
    ("regular/database", 4101246, 1586),
    ("regular/database_arrow_right", 4102832, 1970),
    ("regular/database_checkmark", 4104802, 1909),
    ("regular/database_link", 4106711, 2421),
    ("regular/database_person", 4109132, 1813),
    ("regular/database_search", 4110945, 1953),
    ("regular/database_settings", 4112898, 2474),
    ("regular/database_switch", 4115372, 2176),
    ("regular/decimal_arrow_left", 4117548, 1409),
    ("regular/decimal_arrow_right", 4118957, 1409),
    ("regular/delete", 4120366, 947),
    ("regular/delete_dismiss", 4121313, 1297),
    ("regular/delete_off", 4122610, 1258),
    ("regular/dentist", 4123868, 3611),
    ("regular/design_ideas", 4127479, 2725),
    ("regular/desk", 4130204, 693),
    ("regular/desk_checkmark", 4130897, 1206),
    ("regular/desk_multiple", 4132103, 934),
    ("regular/desk_multiple_checkmark", 4133037, 1476),
    ("regular/desk_sparkle", 4134513, 3509),
    ("regular/desktop", 4138022, 973),
    ("regular/desktop_arrow_down", 4138995, 1447),
    ("regular/desktop_arrow_down_off", 4140442, 1765),
    ("regular/desktop_arrow_right", 4142207, 1449),
    ("regular/desktop_checkmark", 4143656, 1390),
    ("regular/desktop_cursor", 4145046, 1136),
    ("regular/desktop_edit", 4146182, 1205),
    ("regular/desktop_flow", 4147387, 1651),
    ("regular/desktop_keyboard", 4149038, 1927),
    ("regular/desktop_mac", 4150965, 808),
    ("regular/desktop_off", 4151773, 1282),
    ("regular/desktop_pulse", 4153055, 1725),
    ("regular/desktop_signal", 4154780, 2378),
    ("regular/desktop_speaker", 4157158, 2434),
    ("regular/desktop_speaker_off", 4159592, 2757),
    ("regular/desktop_sync", 4162349, 1895),
    ("regular/desktop_toolbox", 4164244, 1636),
    ("regular/desktop_tower", 4165880, 964),
    ("regular/developer_board", 4166844, 2358),
    ("regular/developer_board_search", 4169202, 2605),
    ("regular/device_eq", 4171807, 1190),
    ("regular/device_meeting_room", 4172997, 777),
    ("regular/device_meeting_room_all_in_one", 4173774, 626),
    ("regular/device_meeting_room_bar", 4174400, 1135),
    ("regular/device_meeting_room_remote", 4175535, 1266),
    ("regular/diagram", 4176801, 1311),
    ("regular/dialpad", 4178112, 1939),
    ("regular/dialpad_off", 4180051, 2077),
    ("regular/dialpad_question_mark", 4182128, 2640),
    ("regular/diamond", 4184768, 676),
    ("regular/diamond_dismiss", 4185444, 1167),
    ("regular/diamond_link", 4186611, 1511),
    ("regular/directions", 4188122, 1205),
    ("regular/dishwasher", 4189327, 1033),
    ("regular/dismiss", 4190360, 729),
    ("regular/dismiss_circle", 4191089, 1005),
    ("regular/dismiss_square", 4192094, 957),
    ("regular/diversity", 4193051, 1953),
    ("regular/divider_short", 4195004, 289),
    ("regular/divider_tall", 4195293, 289),
    ("regular/dock", 4195582, 1476),
    ("regular/dock_row", 4197058, 2586),
    ("regular/doctor", 4199644, 916),
    ("regular/document", 4200560, 544),
    ("regular/document_100", 4201104, 1863),
    ("regular/document_add", 4202967, 1084),
    ("regular/document_arrow_down", 4204051, 1075),
    ("regular/document_arrow_down_off", 4205126, 1369),
    ("regular/document_arrow_left", 4206495, 1046),
    ("regular/document_arrow_right", 4207541, 1043),
    ("regular/document_arrow_up", 4208584, 1081),
    ("regular/document_border", 4209665, 595),
    ("regular/document_border_print", 4210260, 1262),
    ("regular/document_briefcase", 4211522, 897),
    ("regular/document_bullet_list", 4212419, 1386),
    ("regular/document_bullet_list_arrow_left", 4213805, 1476),
    ("regular/document_bullet_list_clock", 4215281, 1878),
    ("regular/document_bullet_list_cube", 4217159, 1613),
    ("regular/document_bullet_list_multiple", 4218772, 1490),
    ("regular/document_bullet_list_off", 4220262, 1782),
    ("regular/document_catch_up", 4222044, 1349),
    ("regular/document_checkmark", 4223393, 985),
    ("regular/document_chevron_double", 4224378, 1303),
    ("regular/document_copy", 4225681, 1023),
    ("regular/document_css", 4226704, 3016),
    ("regular/document_csv", 4229720, 2637),
    ("regular/document_cube", 4232357, 1279),
    ("regular/document_data", 4233636, 1037),
    ("regular/document_data_link", 4234673, 1983),
    ("regular/document_data_lock", 4236656, 1326),
    ("regular/document_database", 4237982, 1368),
    ("regular/document_dismiss", 4239350, 1433),
    ("regular/document_edit", 4240783, 911),
    ("regular/document_endnote", 4241694, 1285),
    ("regular/document_error", 4242979, 970),
    ("regular/document_fit", 4243949, 1278),
    ("regular/document_flowchart", 4245227, 1047),
    ("regular/document_folder", 4246274, 1019),
    ("regular/document_footer", 4247293, 950),
    ("regular/document_footer_dismiss", 4248243, 1538),
    ("regular/document_globe", 4249781, 1786),
    ("regular/document_header", 4251567, 909),
    ("regular/document_header_arrow_down", 4252476, 1380),
    ("regular/document_header_dismiss", 4253856, 1520),
    ("regular/document_header_footer", 4255376, 1134),
    ("regular/document_heart", 4256510, 869),
    ("regular/document_heart_pulse", 4257379, 1945),
    ("regular/document_javascript", 4259324, 1498),
    ("regular/document_landscape", 4260822, 536),
    ("regular/document_landscape_data", 4261358, 1250),
    ("regular/document_landscape_split", 4262608, 562),
    ("regular/document_landscape_split_hint", 4263170, 1347),
    ("regular/document_lightning", 4264517, 844),
    ("regular/document_link", 4265361, 1378),
    ("regular/document_lock", 4266739, 951),
    ("regular/document_margins", 4267690, 1058),
    ("regular/document_mention", 4268748, 2004),
    ("regular/document_multiple", 4270752, 905),
    ("regular/document_multiple_percent", 4271657, 1959),
    ("regular/document_multiple_prohibited", 4273616, 1449),
    ("regular/document_one_page", 4275065, 883),
    ("regular/document_one_page_add", 4275948, 1323),
    ("regular/document_one_page_columns", 4277271, 740),
    ("regular/document_one_page_link", 4278011, 1715),
    ("regular/document_one_page_multiple", 4279726, 1259),
    ("regular/document_one_page_multiple_sparkle", 4280985, 4064),
    ("regular/document_one_page_sparkle", 4285049, 3322),
    ("regular/document_page_bottom_center", 4288371, 1787),
    ("regular/document_page_bottom_left", 4290158, 1810),
    ("regular/document_page_bottom_right", 4291968, 1810),
    ("regular/document_page_break", 4293778, 1483),
    ("regular/document_page_number", 4295261, 1806),
    ("regular/document_page_top_center", 4297067, 1813),
    ("regular/document_page_top_left", 4298880, 1808),
    ("regular/document_page_top_right", 4300688, 1810),
    ("regular/document_pdf", 4302498, 1374),
    ("regular/document_percent", 4303872, 1486),
    ("regular/document_pill", 4305358, 1232),
    ("regular/document_print", 4306590, 1153),
    ("regular/document_prohibited", 4307743, 952),
    ("regular/document_question_mark", 4308695, 1285),
    ("regular/document_queue", 4309980, 1295),
    ("regular/document_queue_add", 4311275, 1753),
    ("regular/document_queue_multiple", 4313028, 1612),
    ("regular/document_ribbon", 4314640, 970),
    ("regular/document_save", 4315610, 875),
    ("regular/document_search", 4316485, 1032),
    ("regular/document_signature", 4317517, 993),
    ("regular/document_sparkle", 4318510, 3244),
    ("regular/document_split_hint", 4321754, 1494),
    ("regular/document_split_hint_off", 4323248, 2357),
    ("regular/document_square", 4325605, 595),
    ("regular/document_sync", 4326200, 1509),
    ("regular/document_table", 4327709, 920),
    ("regular/document_table_arrow_right", 4328629, 1371),
    ("regular/document_table_checkmark", 4330000, 1313),
    ("regular/document_table_cube", 4331313, 1728),
    ("regular/document_table_search", 4333041, 1404),
    ("regular/document_table_truck", 4334445, 1772),
    ("regular/document_target", 4336217, 1454),
    ("regular/document_text", 4337671, 962),
    ("regular/document_text_clock", 4338633, 1303),
    ("regular/document_text_extract", 4339936, 958),
    ("regular/document_text_link", 4340894, 1910),
    ("regular/document_text_toolbox", 4342804, 1542),
    ("regular/document_toolbox", 4344346, 1137),
    ("regular/document_width", 4345483, 2026),
    ("regular/document_word", 4347509, 834),
    ("regular/door", 4348343, 599),
    ("regular/door_add", 4348942, 1146),
    ("regular/door_arrow_left", 4350088, 1121),
    ("regular/door_tag", 4351209, 1019),
    ("regular/double_swipe_down", 4352228, 1767),
    ("regular/double_swipe_up", 4353995, 1789),
    ("regular/double_tap_swipe_down", 4355784, 1112),
    ("regular/double_tap_swipe_up", 4356896, 1219),
    ("regular/drafts", 4358115, 1295),
    ("regular/drag", 4359410, 3284),
    ("regular/draw_image", 4362694, 2066),
    ("regular/draw_shape", 4364760, 1431),
    ("regular/draw_text", 4366191, 1367),
    ("regular/drawer", 4367558, 1062),
    ("regular/drawer_add", 4368620, 1394),
    ("regular/drawer_arrow_download", 4370014, 1562),
    ("regular/drawer_dismiss", 4371576, 1436),
    ("regular/drawer_play", 4373012, 1098),
    ("regular/drawer_subtract", 4374110, 1146),
    ("regular/drink_beer", 4375256, 1104),
    ("regular/drink_coffee", 4376360, 1617),
    ("regular/drink_margarita", 4377977, 1360),
    ("regular/drink_to_go", 4379337, 802),
    ("regular/drink_wine", 4380139, 1243),
    ("regular/drive_train", 4381382, 1632),
    ("regular/drop", 4383014, 879),
    ("regular/dual_screen", 4383893, 1178),
    ("regular/dual_screen_add", 4385071, 2031),
    ("regular/dual_screen_arrow_right", 4387102, 2000),
    ("regular/dual_screen_arrow_up", 4389102, 1692),
    ("regular/dual_screen_clock", 4390794, 1561),
    ("regular/dual_screen_closed_alert", 4392355, 1090),
    ("regular/dual_screen_desktop", 4393445, 1614),
    ("regular/dual_screen_dismiss", 4395059, 2083),
    ("regular/dual_screen_group", 4397142, 714),
    ("regular/dual_screen_header", 4397856, 611),
    ("regular/dual_screen_lock", 4398467, 1732),
    ("regular/dual_screen_mirror", 4400199, 1511),
    ("regular/dual_screen_pagination", 4401710, 1308),
    ("regular/dual_screen_settings", 4403018, 2335),
    ("regular/dual_screen_span", 4405353, 1478),
    ("regular/dual_screen_speaker", 4406831, 2972),
    ("regular/dual_screen_status_bar", 4409803, 906),
    ("regular/dual_screen_tablet", 4410709, 1568),
    ("regular/dual_screen_update", 4412277, 1367),
    ("regular/dual_screen_vertical_scroll", 4413644, 1364),
    ("regular/dual_screen_vibrate", 4415008, 2435),
    ("regular/dumbbell", 4417443, 3421),
    ("regular/dust", 4420864, 1512),
    ("regular/earth", 4422376, 4419),
    ("regular/earth_leaf", 4426795, 4275),
    ("regular/edit", 4431070, 832),
    ("regular/edit_arrow_back", 4431902, 1600),
    ("regular/edit_line_horizontal_3", 4433502, 1111),
    ("regular/edit_lock", 4434613, 1417),
    ("regular/edit_off", 4436030, 1205),
    ("regular/edit_person", 4437235, 1295),
    ("regular/edit_prohibited", 4438530, 1426),
    ("regular/edit_settings", 4439956, 2080),
    ("regular/elevator", 4442036, 1295),
    ("regular/emoji", 4443331, 1336),
    ("regular/emoji_add", 4444667, 2238),
    ("regular/emoji_angry", 4446905, 1705),
    ("regular/emoji_edit", 4448610, 1632),
    ("regular/emoji_hand", 4450242, 3465),
    ("regular/emoji_hint", 4453707, 3248),
    ("regular/emoji_laugh", 4456955, 1497),
    ("regular/emoji_meh", 4458452, 960),
    ("regular/emoji_meme", 4459412, 1172),
    ("regular/emoji_multiple", 4460584, 2305),
    ("regular/emoji_sad", 4462889, 1367),
    ("regular/emoji_sad_slight", 4464256, 1384),
    ("regular/emoji_smile_slight", 4465640, 1362),
    ("regular/emoji_sparkle", 4467002, 4552),
    ("regular/emoji_surprise", 4471554, 1059),
    ("regular/engine", 4472613, 1364),
    ("regular/equal_circle", 4473977, 764),
    ("regular/equal_off", 4474741, 740),
    ("regular/eraser", 4475481, 975),
    ("regular/eraser_medium", 4476456, 1394),
    ("regular/eraser_segment", 4477850, 998),
    ("regular/eraser_small", 4478848, 1304),
    ("regular/eraser_tool", 4480152, 478),
    ("regular/error_circle", 4480630, 816),
    ("regular/error_circle_hint", 4481446, 3274),
    ("regular/expand_up_left", 4484720, 993),
    ("regular/expand_up_right", 4485713, 948),
    ("regular/extended_dock", 4486661, 1742),
    ("regular/eye", 4488403, 913),
    ("regular/eye_circle", 4489316, 1889),
    ("regular/eye_lines", 4491205, 1700),
    ("regular/eye_off", 4492905, 1368),
    ("regular/eye_tracking", 4494273, 3182),
    ("regular/eye_tracking_off", 4497455, 3652),
    ("regular/eyedropper", 4501107, 1777),
    ("regular/eyedropper_off", 4502884, 2025),
    ("regular/f_stop", 4504909, 848),
    ("regular/fast_acceleration", 4505757, 2289),
    ("regular/fast_forward", 4508046, 596),
    ("regular/feed", 4508642, 1475),
    ("regular/filmstrip", 4510117, 1315),
    ("regular/filmstrip_arrow_up", 4511432, 1536),
    ("regular/filmstrip_globe", 4512968, 2200),
    ("regular/filmstrip_image", 4515168, 1671),
    ("regular/filmstrip_play", 4516839, 1490),
    ("regular/filmstrip_split", 4518329, 1509),
    ("regular/filter", 4519838, 607),
    ("regular/filter_add", 4520445, 1089),
    ("regular/filter_dismiss", 4521534, 1278),
    ("regular/filter_sync", 4522812, 1500),
    ("regular/fingerprint", 4524312, 3911),
    ("regular/fire", 4528223, 1909),
    ("regular/fireplace", 4530132, 1937),
    ("regular/fixed_width", 4532069, 964),
    ("regular/flag", 4533033, 572),
    ("regular/flag_clock", 4533605, 942),
    ("regular/flag_off", 4534547, 930),
    ("regular/flash", 4535477, 784),
    ("regular/flash_auto", 4536261, 1395),
    ("regular/flash_checkmark", 4537656, 1403),
    ("regular/flash_flow", 4539059, 2359),
    ("regular/flash_off", 4541418, 1144),
    ("regular/flash_settings", 4542562, 2029),
    ("regular/flash_sparkle", 4544591, 3575),
    ("regular/flashlight", 4548166, 1757),
    ("regular/flashlight_off", 4549923, 1288),
    ("regular/flip_horizontal", 4551211, 690),
    ("regular/flip_vertical", 4551901, 682),
    ("regular/flow", 4552583, 864),
    ("regular/flow_arrow", 4553447, 978),
    ("regular/flow_dot", 4554425, 776),
    ("regular/flow_sparkle", 4555201, 2460),
    ("regular/flowchart", 4557661, 1558),
    ("regular/flowchart_circle", 4559219, 916),
    ("regular/fluent", 4560135, 873),
    ("regular/fluid", 4561008, 998),
    ("regular/folder", 4562006, 706),
    ("regular/folder_add", 4562712, 1271),
    ("regular/folder_arrow_left", 4563983, 1230),
    ("regular/folder_arrow_right", 4565213, 1230),
    ("regular/folder_arrow_up", 4566443, 1230),
    ("regular/folder_dismiss", 4567673, 1386),
    ("regular/folder_document", 4569059, 858),
    ("regular/folder_globe", 4569917, 1924),
    ("regular/folder_lightning", 4571841, 991),
    ("regular/folder_link", 4572832, 1686),
    ("regular/folder_mail", 4574518, 989),
    ("regular/folder_multiple", 4575507, 1144),
    ("regular/folder_open", 4576651, 1198),
    ("regular/folder_open_down", 4577849, 1209),
    ("regular/folder_open_vertical", 4579058, 1209),
    ("regular/folder_people", 4580267, 1359),
    ("regular/folder_person", 4581626, 1037),
    ("regular/folder_prohibited", 4582663, 1139),
    ("regular/folder_search", 4583802, 1219),
    ("regular/folder_swap", 4585021, 1383),
    ("regular/folder_sync", 4586404, 1704),
    ("regular/folder_zip", 4588108, 1482),
    ("regular/font_decrease", 4589590, 879),
    ("regular/font_increase", 4590469, 879),
    ("regular/font_space_tracking_in", 4591348, 2121),
    ("regular/font_space_tracking_out", 4593469, 1843),
    ("regular/food", 4595312, 2487),
    ("regular/food_apple", 4597799, 2361),
    ("regular/food_cake", 4600160, 1522),
    ("regular/food_carrot", 4601682, 870),
    ("regular/food_chicken_leg", 4602552, 1686),
    ("regular/food_egg", 4604238, 1650),
    ("regular/food_fish", 4605888, 2448),
    ("regular/food_grains", 4608336, 2020),
    ("regular/food_pizza", 4610356, 2224),
    ("regular/food_toast", 4612580, 1249),
    ("regular/form", 4613829, 1444),
    ("regular/form_multiple", 4615273, 1583),
    ("regular/form_multiple_collection", 4616856, 1913),
    ("regular/form_new", 4618769, 1937),
    ("regular/fps_120", 4620706, 3528),
    ("regular/fps_240", 4624234, 3422),
    ("regular/fps_30", 4627656, 3069),
    ("regular/fps_60", 4630725, 3161),
    ("regular/fps_960", 4633886, 4094),
    ("regular/frame", 4637980, 737),
    ("regular/full_screen_maximize", 4638717, 1058),
    ("regular/full_screen_minimize", 4639775, 1008),
    ("regular/games", 4640783, 1322),
    ("regular/gantt_chart", 4642105, 902),
    ("regular/gas", 4643007, 1592),
    ("regular/gas_pump", 4644599, 1179),
    ("regular/gauge", 4645778, 1797),
    ("regular/gauge_rotate_0", 4647575, 732),
    ("regular/gauge_rotate_315", 4648307, 1052),
    ("regular/gavel", 4649359, 1739),
    ("regular/gesture", 4651098, 873),
    ("regular/gif", 4651971, 2051),
    ("regular/gift", 4654022, 1233),
    ("regular/gift_card", 4655255, 1215),
    ("regular/gift_card_add", 4656470, 1807),
    ("regular/gift_card_arrow_right", 4658277, 1766),
    ("regular/gift_card_money", 4660043, 1838),
    ("regular/gift_card_multiple", 4661881, 1435),
    ("regular/gift_open", 4663316, 2051),
    ("regular/glance", 4665367, 1912),
    ("regular/glance_horizontal", 4667279, 2074),
    ("regular/glance_horizontal_sparkles", 4669353, 4037),
    ("regular/glasses", 4673390, 1653),
    ("regular/glasses_off", 4675043, 1647),
    ("regular/globe", 4676690, 1898),
    ("regular/globe_add", 4678588, 2575),
    ("regular/globe_arrow_forward", 4681163, 2388),
    ("regular/globe_arrow_up", 4683551, 2203),
    ("regular/globe_clock", 4685754, 1989),
    ("regular/globe_desktop", 4687743, 1980),
    ("regular/globe_error", 4689723, 2141),
    ("regular/globe_location", 4691864, 2315),
    ("regular/globe_off", 4694179, 2427),
    ("regular/globe_person", 4696606, 2212),
    ("regular/globe_prohibited", 4698818, 2112),
    ("regular/globe_search", 4700930, 2213),
    ("regular/globe_shield", 4703143, 2195),
    ("regular/globe_surface", 4705338, 2357),
    ("regular/globe_sync", 4707695, 2676),
    ("regular/globe_video", 4710371, 2138),
    ("regular/globe_warning", 4712509, 2263),
    ("regular/grid", 4714772, 1426),
    ("regular/grid_circles", 4716198, 1131),
    ("regular/grid_dots", 4717329, 1385),
    ("regular/group", 4718714, 1374),
    ("regular/group_dismiss", 4720088, 1729),
    ("regular/group_list", 4721817, 1936),
    ("regular/group_return", 4723753, 1673),
    ("regular/guardian", 4725426, 2335),
    ("regular/guest", 4727761, 1427),
    ("regular/guest_add", 4729188, 1809),
    ("regular/guitar", 4730997, 1779),
    ("regular/hand_draw", 4732776, 3130),
    ("regular/hand_left", 4735906, 2305),
    ("regular/hand_left_chat", 4738211, 3027),
    ("regular/hand_multiple", 4741238, 4254),
    ("regular/hand_multiple_stack", 4745492, 4030),
    ("regular/hand_point", 4749522, 1127),
    ("regular/hand_right", 4750649, 2295),
    ("regular/hand_right_off", 4752944, 2144),
    ("regular/hand_wave", 4755088, 3451),
    ("regular/handshake", 4758539, 4566),
    ("regular/haptic_strong", 4763105, 1633),
    ("regular/haptic_weak", 4764738, 1716),
    ("regular/hard_drive", 4766454, 864),
    ("regular/hard_drive_call", 4767318, 1268),
    ("regular/hat_graduation", 4768586, 1713),
    ("regular/hat_graduation_add", 4770299, 2125),
    ("regular/hat_graduation_sparkle", 4772424, 4221),
    ("regular/hd", 4776645, 993),
    ("regular/hd_off", 4777638, 1519),
    ("regular/hdr", 4779157, 2143),
    ("regular/hdr_off", 4781300, 2206),
    ("regular/headphones", 4783506, 655),
    ("regular/headphones_sound_wave", 4784161, 1094),
    ("regular/headset", 4785255, 1027),
    ("regular/headset_add", 4786282, 1680),
    ("regular/headset_vr", 4787962, 1378),
    ("regular/headset_vr_off", 4789340, 1740),
    ("regular/heart", 4791080, 768),
    ("regular/heart_broken", 4791848, 1205),
    ("regular/heart_circle", 4793053, 700),
    ("regular/heart_circle_hint", 4793753, 3490),
    ("regular/heart_off", 4797243, 1195),
    ("regular/heart_pulse", 4798438, 1545),
    ("regular/hexagon", 4799983, 830),
    ("regular/hexagon_sparkle", 4800813, 3366),
    ("regular/hexagon_three", 4804179, 2183),
    ("regular/highlight", 4806362, 1300),
    ("regular/highway", 4807662, 1223),
    ("regular/history", 4808885, 917),
    ("regular/history_dismiss", 4809802, 1653),
    ("regular/home", 4811455, 1121),
    ("regular/home_add", 4812576, 1235),
    ("regular/home_checkmark", 4813811, 1057),
    ("regular/home_database", 4814868, 1409),
    ("regular/home_empty", 4816277, 660),
    ("regular/home_garage", 4816937, 855),
    ("regular/home_heart", 4817792, 1032),
    ("regular/home_money", 4818824, 1261),
    ("regular/home_more", 4820085, 1752),
    ("regular/home_person", 4821837, 1091),
    ("regular/home_split", 4822928, 1198),
    ("regular/hourglass", 4824126, 1130),
    ("regular/hourglass_half", 4825256, 1697),
    ("regular/hourglass_one_quarter", 4826953, 1514),
    ("regular/hourglass_three_quarter", 4828467, 1879),
    ("regular/icons", 4830346, 2624),
    ("regular/image", 4832970, 1136),
    ("regular/image_add", 4834106, 1714),
    ("regular/image_alt_text", 4835820, 1397),
    ("regular/image_arrow_back", 4837217, 1693),
    ("regular/image_arrow_counterclockwise", 4838910, 1818),
    ("regular/image_arrow_forward", 4840728, 1689),
    ("regular/image_border", 4842417, 931),
    ("regular/image_circle", 4843348, 931),
    ("regular/image_copy", 4844279, 1209),
    ("regular/image_edit", 4845488, 1555),
    ("regular/image_globe", 4847043, 2523),
    ("regular/image_multiple", 4849566, 1146),
    ("regular/image_off", 4850712, 1441),
    ("regular/image_prohibited", 4852153, 1543),
    ("regular/image_reflection", 4853696, 1470),
    ("regular/image_search", 4855166, 1524),
    ("regular/image_shadow", 4856690, 1163),
    ("regular/image_sparkle", 4857853, 3945),
    ("regular/image_split", 4861798, 1905),
    ("regular/image_table", 4863703, 923),
    ("regular/immersive_reader", 4864626, 2179),
    ("regular/important", 4866805, 1100),
    ("regular/incognito", 4867905, 1575),
    ("regular/info", 4869480, 793),
    ("regular/info_sparkle", 4870273, 3528),
    ("regular/ink_stroke", 4873801, 2641),
    ("regular/ink_stroke_arrow_down", 4876442, 2897),
    ("regular/ink_stroke_arrow_up_down", 4879339, 3022),
    ("regular/inking_tool", 4882361, 1259),
    ("regular/inprivate_account", 4883620, 1188),
    ("regular/ios_arrow", 4884808, 438),
    ("regular/ios_arrow_ltr", 4885246, 438),
    ("regular/ios_arrow_rtl", 4885684, 438),
    ("regular/iot", 4886122, 2694),
    ("regular/iot_alert", 4888816, 2142),
    ("regular/item_compare", 4890958, 979),
    ("regular/javascript", 4891937, 1153),
    ("regular/key", 4893090, 1647),
    ("regular/key_command", 4894737, 1035),
    ("regular/key_multiple", 4895772, 1788),
    ("regular/key_reset", 4897560, 2663),
    ("regular/keyboard", 4900223, 2084),
    ("regular/keyboard_123", 4902307, 4959),
    ("regular/keyboard_dock", 4907266, 2869),
    ("regular/keyboard_layout_float", 4910135, 2326),
    ("regular/keyboard_layout_one_handed_left", 4912461, 1265),
    ("regular/keyboard_layout_resize", 4913726, 2831),
    ("regular/keyboard_layout_split", 4916557, 2041),
    ("regular/keyboard_off", 4918598, 2139),
    ("regular/keyboard_shift", 4920737, 872),
    ("regular/keyboard_shift_uppercase", 4921609, 1097),
    ("regular/keyboard_tab", 4922706, 820),
    ("regular/kiosk", 4923526, 627),
    ("regular/laptop", 4924153, 600),
    ("regular/laptop_briefcase", 4924753, 874),
    ("regular/laptop_multiple", 4925627, 856),
    ("regular/laptop_off", 4926483, 843),
    ("regular/laptop_person", 4927326, 911),
    ("regular/laptop_settings", 4928237, 1675),
    ("regular/lasso", 4929912, 3551),
    ("regular/launcher_settings", 4933463, 3562),
    ("regular/layer", 4937025, 1374),
    ("regular/layer_diagonal", 4938399, 1286),
    ("regular/layer_diagonal_add", 4939685, 1834),
    ("regular/layer_diagonal_person", 4941519, 1569),
    ("regular/layer_diagonal_sparkle", 4943088, 3874),
    ("regular/layout_add_above", 4946962, 522),
    ("regular/layout_add_below", 4947484, 525),
    ("regular/layout_cell_four", 4948009, 552),
    ("regular/layout_column_four", 4948561, 532),
    ("regular/layout_column_one_third_left", 4949093, 473),
    ("regular/layout_column_one_third_right", 4949566, 476),
    ("regular/layout_column_one_third_right_hint", 4950042, 1191),
    ("regular/layout_column_three", 4951233, 501),
    ("regular/layout_column_two", 4951734, 481),
    ("regular/layout_column_two_edit", 4952215, 838),
    ("regular/layout_column_two_split_left", 4953053, 516),
    ("regular/layout_column_two_split_right", 4953569, 516),
    ("regular/layout_dynamic", 4954085, 523),
    ("regular/layout_infographic", 4954608, 1163),
    ("regular/layout_row_four", 4955771, 531),
    ("regular/layout_row_three", 4956302, 499),
    ("regular/layout_row_two", 4956801, 480),
    ("regular/layout_row_two_settings", 4957281, 1599),
    ("regular/layout_row_two_split_bottom", 4958880, 517),
    ("regular/layout_row_two_split_top", 4959397, 516),
    ("regular/leaf_one", 4959913, 900),
    ("regular/leaf_three", 4960813, 1778),
    ("regular/leaf_two", 4962591, 1554),
    ("regular/learning_app", 4964145, 1476),
    ("regular/library", 4965621, 1818),
    ("regular/lightbulb", 4967439, 1235),
    ("regular/lightbulb_checkmark", 4968674, 1726),
    ("regular/lightbulb_circle", 4970400, 1367),
    ("regular/lightbulb_filament", 4971767, 2018),
    ("regular/lightbulb_person", 4973785, 1681),
    ("regular/lightbulb_pulse", 4975466, 1843),
    ("regular/lightbulb_sparkle", 4977309, 3891),
    ("regular/likert", 4981200, 1768),
    ("regular/line", 4982968, 373),
    ("regular/line_dashes", 4983341, 1322),
    ("regular/line_flow_diagonal_up_right", 4984663, 569),
    ("regular/line_horizontal_1", 4985232, 280),
    ("regular/line_horizontal_1_dashes", 4985512, 589),
    ("regular/line_horizontal_2_dashes_solid", 4986101, 707),
    ("regular/line_horizontal_3", 4986808, 940),
    ("regular/line_horizontal_4", 4987748, 715),
    ("regular/line_style", 4988463, 996),
    ("regular/line_style_sketch", 4989459, 2923),
    ("regular/line_thickness", 4992382, 560),
    ("regular/link", 4992942, 1016),
    ("regular/link_add", 4993958, 1511),
    ("regular/link_dismiss", 4995469, 1606),
    ("regular/link_edit", 4997075, 1551),
    ("regular/link_multiple", 4998626, 940),
    ("regular/link_off", 4999566, 1279),
    ("regular/link_person", 5000845, 1249),
    ("regular/link_settings", 5002094, 2033),
    ("regular/link_square", 5004127, 797),
    ("regular/list", 5004924, 563),
    ("regular/list_bar", 5005487, 1167),
    ("regular/live", 5006654, 1520),
    ("regular/live_off", 5008174, 1363),
    ("regular/local_language", 5009537, 1488),
    ("regular/location", 5011025, 1213),
    ("regular/location_add", 5012238, 1154),
    ("regular/location_arrow", 5013392, 532),
    ("regular/location_checkmark", 5013924, 1162),
    ("regular/location_dismiss", 5015086, 1452),
    ("regular/location_live", 5016538, 1608),
    ("regular/location_off", 5018146, 1493),
    ("regular/location_ripple", 5019639, 2140),
    ("regular/location_settings", 5021779, 2234),
    ("regular/location_target_square", 5024013, 1222),
    ("regular/lock_closed", 5025235, 750),
    ("regular/lock_closed_key", 5025985, 1261),
    ("regular/lock_closed_ribbon", 5027246, 1201),
    ("regular/lock_multiple", 5028447, 1066),
    ("regular/lock_open", 5029513, 823),
    ("regular/lock_shield", 5030336, 1265),
    ("regular/lottery", 5031601, 1832),
    ("regular/luggage", 5033433, 908),
    ("regular/mail", 5034341, 759),
    ("regular/mail_add", 5035100, 1359),
    ("regular/mail_alert", 5036459, 1235),
    ("regular/mail_all_read", 5037694, 854),
    ("regular/mail_arrow_clockwise", 5038548, 1412),
    ("regular/mail_arrow_double_back", 5039960, 1660),
    ("regular/mail_arrow_up", 5041620, 1268),
    ("regular/mail_attach", 5042888, 1568),
    ("regular/mail_checkmark", 5044456, 1204),
    ("regular/mail_clock", 5045660, 1054),
    ("regular/mail_copy", 5046714, 927),
    ("regular/mail_data_bar", 5047641, 1214),
    ("regular/mail_dismiss", 5048855, 1401),
    ("regular/mail_edit", 5050256, 1055),
    ("regular/mail_error", 5051311, 1190),
    ("regular/mail_fish_hook", 5052501, 1460),
    ("regular/mail_inbox", 5053961, 972),
    ("regular/mail_inbox_add", 5054933, 1515),
    ("regular/mail_inbox_all", 5056448, 1339),
    ("regular/mail_inbox_arrow_right", 5057787, 1760),
    ("regular/mail_inbox_arrow_up", 5059547, 1740),
    ("regular/mail_inbox_checkmark", 5061287, 1375),
    ("regular/mail_inbox_dismiss", 5062662, 1566),
    ("regular/mail_link", 5064228, 1691),
    ("regular/mail_list", 5065919, 1460),
    ("regular/mail_multiple", 5067379, 933),
    ("regular/mail_off", 5068312, 1149),
    ("regular/mail_open_person", 5069461, 1004),
    ("regular/mail_prohibited", 5070465, 1171),
    ("regular/mail_read", 5071636, 688),
    ("regular/mail_read_briefcase", 5072324, 1177),
    ("regular/mail_read_multiple", 5073501, 854),
    ("regular/mail_rewind", 5074355, 1130),
    ("regular/mail_template", 5075485, 1191),
    ("regular/mail_unread", 5076676, 1166),
    ("regular/mail_warning", 5077842, 1329),
    ("regular/map", 5079171, 987),
    ("regular/map_drive", 5080158, 1275),
    ("regular/markdown", 5081433, 1036),
    ("regular/match_app_layout", 5082469, 888),
    ("regular/math_format_linear", 5083357, 2209),
    ("regular/math_format_professional", 5085566, 1888),
    ("regular/math_formula", 5087454, 1635),
    ("regular/math_symbols", 5089089, 1542),
    ("regular/maximize", 5090631, 452),
    ("regular/medal", 5091083, 1675),
    ("regular/meet_now", 5092758, 2987),
    ("regular/megaphone", 5095745, 1029),
    ("regular/megaphone_circle", 5096774, 1089),
    ("regular/megaphone_loud", 5097863, 1672),
    ("regular/megaphone_off", 5099535, 1219),
    ("regular/mention", 5100754, 1027),
    ("regular/merge", 5101781, 1009),
    ("regular/mic", 5102790, 915),
    ("regular/mic_link", 5103705, 2114),
    ("regular/mic_off", 5105819, 1430),
    ("regular/mic_prohibited", 5107249, 1323),
    ("regular/mic_pulse", 5108572, 1675),
    ("regular/mic_pulse_off", 5110247, 1749),
    ("regular/mic_record", 5111996, 1317),
    ("regular/mic_settings", 5113313, 1975),
    ("regular/mic_sparkle", 5115288, 3806),
    ("regular/mic_sync", 5119094, 1871),
    ("regular/microphone_chat", 5120965, 1776),
    ("regular/microscope", 5122741, 1333),
    ("regular/midi", 5124074, 1152),
    ("regular/midi_off", 5125226, 1417),
    ("regular/mobile_optimized", 5126643, 1340),
    ("regular/mold", 5127983, 2253),
    ("regular/molecule", 5130236, 1123),
    ("regular/money", 5131359, 1293),
    ("regular/money_calculator", 5132652, 2426),
    ("regular/money_dismiss", 5135078, 1872),
    ("regular/money_hand", 5136950, 3039),
    ("regular/money_off", 5139989, 1689),
    ("regular/money_settings", 5141678, 2299),
    ("regular/more_circle", 5143977, 851),
    ("regular/more_horizontal", 5144828, 595),
    ("regular/more_vertical", 5145423, 595),
    ("regular/mountain_location_bottom", 5146018, 1771),
    ("regular/mountain_location_top", 5147789, 1897),
    ("regular/mountain_trail", 5149686, 2384),
    ("regular/movies_and_tv", 5152070, 1248),
    ("regular/multiplier_1_2x", 5153318, 2878),
    ("regular/multiplier_1_5x", 5156196, 2146),
    ("regular/multiplier_1_8x", 5158342, 2125),
    ("regular/multiplier_1x", 5160467, 1221),
    ("regular/multiplier_2x", 5161688, 2084),
    ("regular/multiplier_5x", 5163772, 1532),
    ("regular/multiselect_ltr", 5165304, 1343),
    ("regular/multiselect_rtl", 5166647, 1345),
    ("regular/music_note_1", 5167992, 817),
    ("regular/music_note_2", 5168809, 1079),
    ("regular/music_note_off_1", 5169888, 1088),
    ("regular/music_note_off_2", 5170976, 1473),
    ("regular/my_location", 5172449, 1018),
    ("regular/navigation", 5173467, 950),
    ("regular/navigation_briefcase", 5174417, 1052),
    ("regular/navigation_person", 5175469, 1145),
    ("regular/navigation_unread", 5176614, 977),
    ("regular/network_check", 5177591, 2541),
    ("regular/new", 5180132, 667),
    ("regular/news", 5180799, 1913),
    ("regular/next", 5182712, 674),
    ("regular/next_frame", 5183386, 635),
    ("regular/note", 5184021, 632),
    ("regular/note_add", 5184653, 1241),
    ("regular/note_edit", 5185894, 977),
    ("regular/notebook", 5186871, 1179),
    ("regular/notebook_add", 5188050, 1851),
    ("regular/notebook_error", 5189901, 1786),
    ("regular/notebook_lightning", 5191687, 1529),
    ("regular/notebook_question_mark", 5193216, 2156),
    ("regular/notebook_section", 5195372, 620),
    ("regular/notebook_section_arrow_right", 5195992, 1174),
    ("regular/notebook_subsection", 5197166, 627),
    ("regular/notebook_sync", 5197793, 2131),
    ("regular/notepad", 5199924, 1320),
    ("regular/notepad_person", 5201244, 1477),
    ("regular/notepad_person_off", 5202721, 2076),
    ("regular/notepad_sparkle", 5204797, 3934),
    ("regular/number_circle_0", 5208731, 1039),
    ("regular/number_circle_1", 5209770, 827),
    ("regular/number_circle_2", 5210597, 1545),
    ("regular/number_circle_3", 5212142, 1934),
    ("regular/number_circle_4", 5214076, 695),
    ("regular/number_circle_5", 5214771, 1294),
    ("regular/number_circle_6", 5216065, 1066),
    ("regular/number_circle_7", 5217131, 780),
    ("regular/number_circle_8", 5217911, 972),
    ("regular/number_circle_9", 5218883, 1063),
    ("regular/number_row", 5219946, 1256),
    ("regular/number_symbol", 5221202, 1280),
    ("regular/number_symbol_dismiss", 5222482, 1803),
    ("regular/number_symbol_square", 5224285, 1361),
    ("regular/omega", 5225646, 965),
    ("regular/open", 5226611, 916),
    ("regular/open_folder", 5227527, 1588),
    ("regular/open_off", 5229115, 1378),
    ("regular/options", 5230493, 1171),
    ("regular/options_speaker", 5231664, 1769),
    ("regular/organization", 5233433, 1498),
    ("regular/organization_add", 5234931, 1560),
    ("regular/organization_horizontal", 5236491, 1541),
    ("regular/orientation", 5238032, 1832),
    ("regular/orientation_portrait", 5239864, 1915),
    ("regular/oval", 5241779, 396),
    ("regular/oven", 5242175, 1059),
    ("regular/padding_down", 5243234, 1380),
    ("regular/padding_left", 5244614, 1374),
    ("regular/padding_right", 5245988, 1392),
    ("regular/padding_top", 5247380, 1358),
    ("regular/page_fit", 5248738, 1360),
    ("regular/paint_brush", 5250098, 982),
    ("regular/paint_brush_arrow_down", 5251080, 1892),
    ("regular/paint_brush_arrow_up", 5252972, 1836),
    ("regular/paint_brush_sparkle", 5254808, 3912),
    ("regular/paint_brush_subtract", 5258720, 1200),
    ("regular/paint_bucket", 5259920, 1158),
    ("regular/paint_bucket_brush", 5261078, 2882),
    ("regular/pair", 5263960, 1902),
    ("regular/panel_left", 5265862, 469),
    ("regular/panel_left_add", 5266331, 1034),
    ("regular/panel_left_contract", 5267365, 1045),
    ("regular/panel_left_expand", 5268410, 934),
    ("regular/panel_left_header", 5269344, 497),
    ("regular/panel_left_header_add", 5269841, 1061),
    ("regular/panel_left_header_key", 5270902, 1036),
    ("regular/panel_left_key", 5271938, 1012),
    ("regular/panel_left_text", 5272950, 959),
    ("regular/panel_left_text_add", 5273909, 1521),
    ("regular/panel_left_text_dismiss", 5275430, 1616),
    ("regular/panel_right", 5277046, 474),
    ("regular/panel_right_contract", 5277520, 1037),
    ("regular/panel_right_cursor", 5278557, 861),
    ("regular/panel_right_gallery", 5279418, 530),
    ("regular/panel_top_gallery", 5279948, 526),
    ("regular/password", 5280474, 1669),
    ("regular/password_clock", 5282143, 1804),
    ("regular/patch", 5283947, 2533),
    ("regular/patient", 5286480, 1288),
    ("regular/pause", 5287768, 775),
    ("regular/pause_circle", 5288543, 697),
    ("regular/payment", 5289240, 626),
    ("regular/payment_wireless", 5289866, 1287),
    ("regular/pen", 5291153, 1002),
    ("regular/pen_dismiss", 5292155, 1578),
    ("regular/pen_off", 5293733, 1279),
    ("regular/pen_prohibited", 5295012, 1445),
    ("regular/pen_sparkle", 5296457, 3817),
    ("regular/pen_sync", 5300274, 1939),
    ("regular/people", 5302213, 2571),
    ("regular/people_add", 5304784, 1958),
    ("regular/people_audience", 5306742, 1965),
    ("regular/people_call", 5308707, 2253),
    ("regular/people_chat", 5310960, 2158),
    ("regular/people_checkmark", 5313118, 1854),
    ("regular/people_communication", 5314972, 2234),
    ("regular/people_community", 5317206, 2026),
    ("regular/people_community_add", 5319232, 2162),
    ("regular/people_edit", 5321394, 1932),
    ("regular/people_error", 5323326, 1856),
    ("regular/people_interwoven", 5325182, 2772),
    ("regular/people_link", 5327954, 2372),
    ("regular/people_list", 5330326, 2182),
    ("regular/people_lock", 5332508, 1975),
    ("regular/people_money", 5334483, 1954),
    ("regular/people_prohibited", 5336437, 1826),
    ("regular/people_queue", 5338263, 2222),
    ("regular/people_search", 5340485, 1487),
    ("regular/people_settings", 5341972, 2480),
    ("regular/people_star", 5344452, 1930),
    ("regular/people_subtract", 5346382, 1874),
    ("regular/people_swap", 5348256, 1983),
    ("regular/people_sync", 5350239, 2391),
    ("regular/people_team", 5352630, 1987),
    ("regular/people_team_add", 5354617, 2704),
    ("regular/people_team_delete", 5357321, 2762),
    ("regular/people_team_toolbox", 5360083, 2384),
    ("regular/person", 5362467, 1204),
    ("regular/person_accounts", 5363671, 1497),
    ("regular/person_add", 5365168, 2054),
    ("regular/person_alert", 5367222, 1616),
    ("regular/person_alert_off", 5368838, 1860),
    ("regular/person_arrow_back", 5370698, 1666),
    ("regular/person_arrow_left", 5372364, 1919),
    ("regular/person_arrow_right", 5374283, 1918),
    ("regular/person_available", 5376201, 1620),
    ("regular/person_board", 5377821, 1632),
    ("regular/person_board_add", 5379453, 2190),
    ("regular/person_briefcase", 5381643, 1311),
    ("regular/person_call", 5382954, 1570),
    ("regular/person_chat", 5384524, 1649),
    ("regular/person_circle", 5386173, 666),
    ("regular/person_circle_off", 5386839, 1207),
    ("regular/person_clock", 5388046, 1388),
    ("regular/person_delete", 5389434, 2094),
    ("regular/person_edit", 5391528, 1285),
    ("regular/person_error", 5392813, 1396),
    ("regular/person_feedback", 5394209, 1347),
    ("regular/person_guest", 5395556, 1227),
    ("regular/person_head_hint", 5396783, 2811),
    ("regular/person_heart", 5399594, 1412),
    ("regular/person_home", 5401006, 1308),
    ("regular/person_info", 5402314, 1688),
    ("regular/person_key", 5404002, 1590),
    ("regular/person_lightbulb", 5405592, 1394),
    ("regular/person_link", 5406986, 2053),
    ("regular/person_lock", 5409039, 1660),
    ("regular/person_mail", 5410699, 1381),
    ("regular/person_money", 5412080, 1810),
    ("regular/person_note", 5413890, 1783),
    ("regular/person_passkey", 5415673, 1674),
    ("regular/person_phone", 5417347, 1465),
    ("regular/person_pill", 5418812, 1590),
    ("regular/person_prohibited", 5420402, 1654),
    ("regular/person_question_mark", 5422056, 2222),
    ("regular/person_ribbon", 5424278, 1400),
    ("regular/person_search", 5425678, 1487),
    ("regular/person_shield", 5427165, 1376),
    ("regular/person_sound_spatial", 5428541, 2793),
    ("regular/person_square", 5431334, 724),
    ("regular/person_square_add", 5432058, 1313),
    ("regular/person_square_checkmark", 5433371, 1210),
    ("regular/person_star", 5434581, 1600),
    ("regular/person_starburst", 5436181, 3215),
    ("regular/person_subtract", 5439396, 1345),
    ("regular/person_support", 5440741, 2105),
    ("regular/person_swap", 5442846, 1842),
    ("regular/person_sync", 5444688, 2391),
    ("regular/person_tag", 5447079, 1498),
    ("regular/person_tentative", 5448577, 1530),
    ("regular/person_voice", 5450107, 1988),
    ("regular/person_walking", 5452095, 3050),
    ("regular/person_warning", 5455145, 1567),
    ("regular/phone", 5456712, 674),
    ("regular/phone_add", 5457386, 1535),
    ("regular/phone_arrow_right", 5458921, 1501),
    ("regular/phone_briefcase", 5460422, 990),
    ("regular/phone_chat", 5461412, 1304),
    ("regular/phone_checkmark", 5462716, 1129),
    ("regular/phone_desktop", 5463845, 1319),
    ("regular/phone_dismiss", 5465164, 1593),
    ("regular/phone_edit", 5466757, 1078),
    ("regular/phone_footer_arrow_down", 5467835, 1042),
    ("regular/phone_header_arrow_up", 5468877, 1047),
    ("regular/phone_key", 5469924, 1177),
    ("regular/phone_laptop", 5471101, 1267),
    ("regular/phone_link_setup", 5472368, 1753),
    ("regular/phone_lock", 5474121, 1206),
    ("regular/phone_multiple", 5475327, 811),
    ("regular/phone_multiple_settings", 5476138, 1948),
    ("regular/phone_page_header", 5478086, 387),
    ("regular/phone_pagination", 5478473, 1077),
    ("regular/phone_person", 5479550, 973),
    ("regular/phone_screen_time", 5480523, 990),
    ("regular/phone_shake", 5481513, 3417),
    ("regular/phone_span_in", 5484930, 1973),
    ("regular/phone_span_out", 5486903, 2029),
    ("regular/phone_speaker", 5488932, 2115),
    ("regular/phone_status_bar", 5491047, 606),
    ("regular/phone_subtract", 5491653, 984),
    ("regular/phone_tablet", 5492637, 1370),
    ("regular/phone_update", 5494007, 1125),
    ("regular/phone_update_checkmark", 5495132, 1535),
    ("regular/phone_vertical_scroll", 5496667, 1137),
    ("regular/phone_vibrate", 5497804, 1969),
    ("regular/photo_filter", 5499773, 790),
    ("regular/pi", 5500563, 953),
    ("regular/picture_in_picture", 5501516, 503),
    ("regular/picture_in_picture_enter", 5502019, 820),
    ("regular/picture_in_picture_exit", 5502839, 929),
    ("regular/pill", 5503768, 1060),
    ("regular/pin", 5504828, 901),
    ("regular/pin_off", 5505729, 1014),
    ("regular/pipeline", 5506743, 777),
    ("regular/pivot", 5507520, 1551),
    ("regular/planet", 5509071, 2189),
    ("regular/plant_cattail", 5511260, 1881),
    ("regular/plant_grass", 5513141, 2491),
    ("regular/plant_ragweed", 5515632, 1633),
    ("regular/play", 5517265, 487),
    ("regular/play_circle", 5517752, 591),
    ("regular/play_circle_hint", 5518343, 2978),
    ("regular/play_circle_hint_half", 5521321, 2294),
    ("regular/play_circle_sparkle", 5523615, 3367),
    ("regular/plug_connected", 5526982, 1554),
    ("regular/plug_connected_settings", 5528536, 2589),
    ("regular/plug_disconnected", 5531125, 1752),
    ("regular/plug_puzzle", 5532877, 1665),
    ("regular/point_scan", 5534542, 1181),
    ("regular/poll", 5535723, 1291),
    ("regular/poll_horizontal", 5537014, 1397),
    ("regular/poll_off", 5538411, 1781),
    ("regular/port_hdmi", 5540192, 1565),
    ("regular/port_micro_usb", 5541757, 1307),
    ("regular/port_usb_a", 5543064, 869),
    ("regular/port_usb_c", 5543933, 774),
    ("regular/position_backward", 5544707, 1072),
    ("regular/position_forward", 5545779, 1119),
    ("regular/position_to_back", 5546898, 1482),
    ("regular/position_to_front", 5548380, 1346),
    ("regular/power", 5549726, 941),
    ("regular/predictions", 5550667, 2538),
    ("regular/premium", 5553205, 1248),
    ("regular/premium_person", 5554453, 1761),
    ("regular/presence_available", 5556214, 676),
    ("regular/presence_away", 5556890, 597),
    ("regular/presence_blocked", 5557487, 505),
    ("regular/presence_dnd", 5557992, 497),
    ("regular/presence_offline", 5558489, 865),
    ("regular/presence_oof", 5559354, 785),
    ("regular/presence_tentative", 5560139, 586),
    ("regular/presence_unknown", 5560725, 358),
    ("regular/presenter", 5561083, 1184),
    ("regular/presenter_off", 5562267, 1775),
    ("regular/preview_link", 5564042, 1313),
    ("regular/previous", 5565355, 663),
    ("regular/previous_frame", 5566018, 707),
    ("regular/print", 5566725, 1199),
    ("regular/print_add", 5567924, 1695),
    ("regular/production", 5569619, 1313),
    ("regular/production_checkmark", 5570932, 1569),
    ("regular/prohibited", 5572501, 529),
    ("regular/prohibited_multiple", 5573030, 828),
    ("regular/projection_screen", 5573858, 602),
    ("regular/projection_screen_dismiss", 5574460, 1265),
    ("regular/projection_screen_text", 5575725, 1044),
    ("regular/prompt", 5576769, 3330),
    ("regular/protocol_handler", 5580099, 1138),
    ("regular/pulse", 5581237, 713),
    ("regular/pulse_square", 5581950, 1054),
    ("regular/puzzle_cube", 5583004, 580),
    ("regular/puzzle_cube_piece", 5583584, 1029),
    ("regular/puzzle_piece", 5584613, 2101),
    ("regular/qr_code", 5586714, 1258),
    ("regular/question", 5587972, 831),
    ("regular/question_circle", 5588803, 1045),
    ("regular/quiz", 5589848, 1605),
    ("regular/quiz_new", 5591453, 2141),
    ("regular/radio_button", 5593594, 520),
    ("regular/rating_mature", 5594114, 926),
    ("regular/ratio_one_to_one", 5595040, 1400),
    ("regular/re_order", 5596440, 534),
    ("regular/re_order_dots_horizontal", 5596974, 872),
    ("regular/re_order_dots_vertical", 5597846, 872),
    ("regular/re_order_vertical", 5598718, 514),
    ("regular/read_aloud", 5599232, 1346),
    ("regular/reading_list", 5600578, 1303),
    ("regular/reading_list_add", 5601881, 2117),
    ("regular/reading_mode_mobile", 5603998, 1469),
    ("regular/real_estate", 5605467, 1219),
    ("regular/receipt", 5606686, 945),
    ("regular/receipt_add", 5607631, 1373),
    ("regular/receipt_bag", 5609004, 1386),
    ("regular/receipt_cube", 5610390, 1485),
    ("regular/receipt_money", 5611875, 1317),
    ("regular/receipt_play", 5613192, 1128),
    ("regular/receipt_sparkles", 5614320, 3701),
    ("regular/record", 5618021, 497),
    ("regular/record_stop", 5618518, 521),
    ("regular/rectangle_landscape", 5619039, 448),
    ("regular/rectangle_landscape_hint_copy", 5619487, 2216),
    ("regular/rectangle_landscape_sparkle", 5621703, 3198),
    ("regular/rectangle_landscape_sync", 5624901, 1445),
    ("regular/rectangle_landscape_sync_off", 5626346, 1713),
    ("regular/rectangle_portrait", 5628059, 450),
    ("regular/remix_add", 5628509, 1057),
    ("regular/rename", 5629566, 964),
    ("regular/rename_a", 5630530, 1362),
    ("regular/replay", 5631892, 941),
    ("regular/resize", 5632833, 1123),
    ("regular/resize_image", 5633956, 1291),
    ("regular/resize_large", 5635247, 1491),
    ("regular/resize_small", 5636738, 1427),
    ("regular/resize_table", 5638165, 1282),
    ("regular/resize_video", 5639447, 1891),
    ("regular/reward", 5641338, 1064),
    ("regular/rewind", 5642402, 644),
    ("regular/rhombus", 5643046, 581),
    ("regular/ribbon", 5643627, 838),
    ("regular/ribbon_add", 5644465, 1613),
    ("regular/ribbon_off", 5646078, 1278),
    ("regular/ribbon_star", 5647356, 1213),
    ("regular/road", 5648569, 900),
    ("regular/road_cone", 5649469, 654),
    ("regular/rocket", 5650123, 2771),
    ("regular/rotate_left", 5652894, 1491),
    ("regular/rotate_right", 5654385, 1704),
    ("regular/router", 5656089, 1215),
    ("regular/router_off", 5657304, 1741),
    ("regular/row_child", 5659045, 865),
    ("regular/row_triple", 5659910, 1319),
    ("regular/rss", 5661229, 1228),
    ("regular/ruler", 5662457, 840),
    ("regular/run", 5663297, 2004),
    ("regular/sanitize", 5665301, 4036),
    ("regular/save", 5669337, 939),
    ("regular/save_arrow_right", 5670276, 1415),
    ("regular/save_copy", 5671691, 1085),
    ("regular/save_edit", 5672776, 1307),
    ("regular/save_multiple", 5674083, 1149),
    ("regular/save_sync", 5675232, 1901),
    ("regular/savings", 5677133, 3398),
    ("regular/scale_fill", 5680531, 2134),
    ("regular/scale_fit", 5682665, 1287),
    ("regular/scales", 5683952, 1264),
    ("regular/scan", 5685216, 1714),
    ("regular/scan_camera", 5686930, 1533),
    ("regular/scan_dash", 5688463, 1172),
    ("regular/scan_object", 5689635, 1383),
    ("regular/scan_person", 5691018, 1845),
    ("regular/scan_qr_code", 5692863, 1081),
    ("regular/scan_table", 5693944, 1585),
    ("regular/scan_text", 5695529, 1435),
    ("regular/scan_thumb_up", 5696964, 2761),
    ("regular/scan_thumb_up_off", 5699725, 3101),
    ("regular/scan_type", 5702826, 1381),
    ("regular/scan_type_checkmark", 5704207, 1570),
    ("regular/scan_type_off", 5705777, 1907),
    ("regular/scratchpad", 5707684, 2398),
    ("regular/screen_search", 5710082, 878),
    ("regular/screenshot", 5710960, 1284),
    ("regular/screenshot_record", 5712244, 1492),
    ("regular/script", 5713736, 1008),
    ("regular/search", 5714744, 570),
    ("regular/search_info", 5715314, 853),
    ("regular/search_sparkle", 5716167, 3271),
    ("regular/search_square", 5719438, 876),
    ("regular/search_visual", 5720314, 1415),
    ("regular/seat", 5721729, 951),
    ("regular/seat_add", 5722680, 1530),
    ("regular/select_all_off", 5724210, 684),
    ("regular/select_all_on", 5724894, 1000),
    ("regular/select_object", 5725894, 1146),
    ("regular/select_object_skew", 5727040, 2020),
    ("regular/select_object_skew_dismiss", 5729060, 2513),
    ("regular/select_object_skew_edit", 5731573, 2232),
    ("regular/send", 5733805, 668),
    ("regular/send_beaker", 5734473, 1273),
    ("regular/send_clock", 5735746, 1059),
    ("regular/send_copy", 5736805, 1388),
    ("regular/send_person", 5738193, 1064),
    ("regular/serial_port", 5739257, 2520),
    ("regular/serial_port_off", 5741777, 1893),
    ("regular/server", 5743670, 865),
    ("regular/server_link", 5744535, 1810),
    ("regular/service_bell", 5746345, 1162),
    ("regular/settings", 5747507, 3282),
    ("regular/settings_chat", 5750789, 3928),
    ("regular/settings_cog_multiple", 5754717, 4568),
    ("regular/shape_exclude", 5759285, 2303),
    ("regular/shape_intersect", 5761588, 1104),
    ("regular/shape_organic", 5762692, 1606),
    ("regular/shape_subtract", 5764298, 1580),
    ("regular/shape_union", 5765878, 2175),
    ("regular/shapes", 5768053, 699),
    ("regular/share", 5768752, 1789),
    ("regular/share_android", 5770541, 1507),
    ("regular/share_close_tray", 5772048, 916),
    ("regular/share_ios", 5772964, 836),
    ("regular/share_multiple", 5773800, 1572),
    ("regular/share_screen_person", 5775372, 780),
    ("regular/share_screen_person_overlay", 5776152, 897),
    ("regular/share_screen_person_overlay_inside", 5777049, 853),
    ("regular/share_screen_person_p", 5777902, 1047),
    ("regular/share_screen_start", 5778949, 910),
    ("regular/share_screen_stop", 5779859, 971),
    ("regular/shield", 5780830, 622),
    ("regular/shield_add", 5781452, 1307),
    ("regular/shield_arrow_right", 5782759, 1345),
    ("regular/shield_badge", 5784104, 1556),
    ("regular/shield_checkmark", 5785660, 1203),
    ("regular/shield_dismiss", 5786863, 1196),
    ("regular/shield_error", 5788059, 981),
    ("regular/shield_globe", 5789040, 1638),
    ("regular/shield_keyhole", 5790678, 902),
    ("regular/shield_lock", 5791580, 1194),
    ("regular/shield_prohibited", 5792774, 1145),
    ("regular/shield_question", 5793919, 1235),
    ("regular/shield_settings", 5795154, 1915),
    ("regular/shield_task", 5797069, 943),
    ("regular/shifts", 5798012, 716),
    ("regular/shifts_30_minutes", 5798728, 2972),
    ("regular/shifts_activity", 5801700, 1881),
    ("regular/shifts_add", 5803581, 1204),
    ("regular/shifts_availability", 5804785, 1614),
    ("regular/shifts_checkmark", 5806399, 1102),
    ("regular/shifts_day", 5807501, 1909),
    ("regular/shifts_open", 5809410, 949),
    ("regular/shifts_prohibited", 5810359, 1069),
    ("regular/shifts_question_mark", 5811428, 1725),
    ("regular/shifts_team", 5813153, 1439),
    ("regular/shopping_bag", 5814592, 807),
    ("regular/shopping_bag_add", 5815399, 1317),
    ("regular/shopping_bag_arrow_left", 5816716, 1510),
    ("regular/shopping_bag_checkmark", 5818226, 1208),
    ("regular/shopping_bag_dismiss", 5819434, 1407),
    ("regular/shopping_bag_pause", 5820841, 1180),
    ("regular/shopping_bag_percent", 5822021, 1707),
    ("regular/shopping_bag_play", 5823728, 1754),
    ("regular/shopping_bag_tag", 5825482, 1278),
    ("regular/shortpick", 5826760, 2291),
    ("regular/showerhead", 5829051, 1902),
    ("regular/sign_out", 5830953, 1269),
    ("regular/signature", 5832222, 2041),
    ("regular/sim", 5834263, 969),
    ("regular/sine_wave_dots", 5835232, 1908),
    ("regular/skip_back_10", 5837140, 2008),
    ("regular/skip_back_15", 5839148, 2068),
    ("regular/skip_forward_10", 5841216, 2000),
    ("regular/skip_forward_15", 5843216, 2064),
    ("regular/skip_forward_30", 5845280, 3291),
    ("regular/skip_forward_tab", 5848571, 1013),
    ("regular/slash_forward", 5849584, 368),
    ("regular/sleep", 5849952, 1405),
    ("regular/slide_add", 5851357, 1007),
    ("regular/slide_arrow_forward", 5852364, 1490),
    ("regular/slide_arrow_right", 5853854, 1414),
    ("regular/slide_content", 5855268, 1045),
    ("regular/slide_eraser", 5856313, 884),
    ("regular/slide_grid", 5857197, 1203),
    ("regular/slide_hide", 5858400, 2913),
    ("regular/slide_layout", 5861313, 813),
    ("regular/slide_link", 5862126, 1431),
    ("regular/slide_microphone", 5863557, 1460),
    ("regular/slide_multiple", 5865017, 696),
    ("regular/slide_multiple_arrow_right", 5865713, 1221),
    ("regular/slide_multiple_search", 5866934, 1086),
    ("regular/slide_play", 5868020, 771),
    ("regular/slide_record", 5868791, 1318),
    ("regular/slide_search", 5870109, 1275),
    ("regular/slide_settings", 5871384, 1534),
    ("regular/slide_size", 5872918, 1294),
    ("regular/slide_text", 5874212, 881),
    ("regular/slide_text_call", 5875093, 1446),
    ("regular/slide_text_cursor", 5876539, 1192),
    ("regular/slide_text_edit", 5877731, 1230),
    ("regular/slide_text_multiple", 5878961, 1257),
    ("regular/slide_text_person", 5880218, 1224),
    ("regular/slide_text_sparkle", 5881442, 3630),
    ("regular/slide_text_title", 5885072, 579),
    ("regular/slide_text_title_add", 5885651, 1143),
    ("regular/slide_text_title_checkmark", 5886794, 1039),
    ("regular/slide_text_title_edit", 5887833, 928),
    ("regular/slide_transition", 5888761, 530),
    ("regular/smartwatch", 5889291, 820),
    ("regular/smartwatch_dot", 5890111, 1115),
    ("regular/snooze", 5891226, 1087),
    ("regular/sound_source", 5892313, 1484),
    ("regular/sound_wave_circle", 5893797, 977),
    ("regular/sound_wave_circle_add", 5894774, 1583),
    ("regular/sound_wave_circle_sparkle", 5896357, 3794),
    ("regular/sound_wave_circle_sparkle_off", 5900151, 4105),
    ("regular/sound_wave_circle_subtract", 5904256, 1377),
    ("regular/space_3d", 5905633, 816),
    ("regular/spacebar", 5906449, 463),
    ("regular/sparkle", 5906912, 3750),
    ("regular/sparkle_action", 5910662, 2195),
    ("regular/sparkle_circle", 5912857, 1433),
    ("regular/sparkle_circle_off", 5914290, 1777),
    ("regular/sparkle_info", 5916067, 4095),
    ("regular/sparkle_off", 5920162, 3696),
    ("regular/spatula_spoon", 5923858, 2712),
    ("regular/speaker_0", 5926570, 608),
    ("regular/speaker_1", 5927178, 1005),
    ("regular/speaker_2", 5928183, 1439),
    ("regular/speaker_bluetooth", 5929622, 1350),
    ("regular/speaker_box", 5930972, 838),
    ("regular/speaker_edit", 5931810, 1638),
    ("regular/speaker_mute", 5933448, 1201),
    ("regular/speaker_off", 5934649, 1537),
    ("regular/speaker_settings", 5936186, 1705),
    ("regular/speaker_usb", 5937891, 1061),
    ("regular/split_horizontal", 5938952, 641),
    ("regular/split_vertical", 5939593, 640),
    ("regular/sport", 5940233, 2034),
    ("regular/sport_american_football", 5942267, 978),
    ("regular/sport_baseball", 5943245, 2695),
    ("regular/sport_basketball", 5945940, 2605),
    ("regular/sport_cricket_ball", 5948545, 1794),
    ("regular/sport_cricket_bat", 5950339, 1191),
    ("regular/sport_hockey", 5951530, 2584),
    ("regular/sport_soccer", 5954114, 1559),
    ("regular/square", 5955673, 448),
    ("regular/square_arrow_forward", 5956121, 1054),
    ("regular/square_dovetail_joint", 5957175, 848),
    ("regular/square_hint", 5958023, 1506),
    ("regular/square_hint_apps", 5959529, 1551),
    ("regular/square_hint_hexagon", 5961080, 1938),
    ("regular/square_hint_sparkles", 5963018, 3849),
    ("regular/square_multiple", 5966867, 780),
    ("regular/square_shadow", 5967647, 538),
    ("regular/square_text_arrow_repeat_all", 5968185, 2327),
    ("regular/stack", 5970512, 768),
    ("regular/stack_add", 5971280, 1390),
    ("regular/stack_arrow_forward", 5972670, 1386),
    ("regular/stack_off", 5974056, 1292),
    ("regular/stack_star", 5975348, 1403),
    ("regular/stack_vertical", 5976751, 780),
    ("regular/star", 5977531, 961),
    ("regular/star_add", 5978492, 1473),
    ("regular/star_arrow_back", 5979965, 1416),
    ("regular/star_arrow_right_end", 5981381, 1421),
    ("regular/star_arrow_right_start", 5982802, 1409),
    ("regular/star_checkmark", 5984211, 1278),
    ("regular/star_dismiss", 5985489, 1523),
    ("regular/star_edit", 5987012, 1119),
    ("regular/star_emphasis", 5988131, 1914),
    ("regular/star_half", 5990045, 926),
    ("regular/star_line_horizontal_3", 5990971, 1201),
    ("regular/star_off", 5992172, 1164),
    ("regular/star_one_quarter", 5993336, 925),
    ("regular/star_prohibited", 5994261, 1318),
    ("regular/star_settings", 5995579, 1895),
    ("regular/star_three_quarter", 5997474, 833),
    ("regular/status", 5998307, 1133),
    ("regular/step", 5999440, 511),
    ("regular/steps", 5999951, 784),
    ("regular/stethoscope", 6000735, 1066),
    ("regular/sticker", 6001801, 1374),
    ("regular/sticker_add", 6003175, 2025),
    ("regular/stop", 6005200, 449),
    ("regular/storage", 6005649, 730),
    ("regular/store_microsoft", 6006379, 641),
    ("regular/stream", 6007020, 1019),
    ("regular/street_sign", 6008039, 829),
    ("regular/style_guide", 6008868, 1202),
    ("regular/sub_grid", 6010070, 965),
    ("regular/subtitles", 6011035, 1046),
    ("regular/subtract", 6012081, 324),
    ("regular/subtract_circle", 6012405, 606),
    ("regular/subtract_parentheses", 6013011, 1000),
    ("regular/subtract_square", 6014011, 594),
    ("regular/surface_earbuds", 6014605, 2801),
    ("regular/surface_hub", 6017406, 1005),
    ("regular/swimming_pool", 6018411, 3332),
    ("regular/swipe_down", 6021743, 965),
    ("regular/swipe_right", 6022708, 965),
    ("regular/swipe_up", 6023673, 970),
    ("regular/symbols", 6024643, 2886),
    ("regular/syringe", 6027529, 1870),
    ("regular/system", 6029399, 452),
    ("regular/tab", 6029851, 452),
    ("regular/tab_add", 6030303, 1017),
    ("regular/tab_arrow_left", 6031320, 976),
    ("regular/tab_desktop", 6032296, 551),
    ("regular/tab_desktop_arrow_clockwise", 6032847, 1143),
    ("regular/tab_desktop_bottom", 6033990, 553),
    ("regular/tab_desktop_image", 6034543, 1068),
    ("regular/tab_desktop_link", 6035611, 1532),
    ("regular/tab_desktop_multiple", 6037143, 854),
    ("regular/tab_desktop_multiple_bottom", 6037997, 884),
    ("regular/tab_desktop_multiple_sparkle", 6038881, 3683),
    ("regular/tab_desktop_search", 6042564, 1031),
    ("regular/tab_group", 6043595, 842),
    ("regular/tab_in_private", 6044437, 916),
    ("regular/tab_inprivate_account", 6045353, 1249),
    ("regular/tab_prohibited", 6046602, 897),
    ("regular/tab_shield_dismiss", 6047499, 1673),
    ("regular/table", 6049172, 661),
    ("regular/table_add", 6049833, 1256),
    ("regular/table_alt_text", 6051089, 971),
    ("regular/table_arrow_repeat_all", 6052060, 2102),
    ("regular/table_arrow_up", 6054162, 1545),
    ("regular/table_bottom_row", 6055707, 532),
    ("regular/table_cell_add", 6056239, 1395),
    ("regular/table_cell_center", 6057634, 636),
    ("regular/table_cell_center_arrow_repeat_all", 6058270, 2040),
    ("regular/table_cell_center_edit", 6060310, 960),
    ("regular/table_cell_center_link", 6061270, 1611),
    ("regular/table_cell_center_search", 6062881, 1069),
    ("regular/table_cell_cross", 6063950, 858),
    ("regular/table_cell_cross_brush", 6064808, 2324),
    ("regular/table_cell_edit", 6067132, 987),
    ("regular/table_cells_merge", 6068119, 1244),
    ("regular/table_cells_split", 6069363, 577),
    ("regular/table_column_top_bottom", 6069940, 614),
    ("regular/table_column_top_bottom_arrow_repeat_all", 6070554, 2098),
    ("regular/table_column_top_bottom_edit", 6072652, 950),
    ("regular/table_column_top_bottom_link", 6073602, 1585),
    ("regular/table_column_top_bottom_search", 6075187, 1128),
    ("regular/table_cursor", 6076315, 1035),
    ("regular/table_delete_column", 6077350, 1974),
    ("regular/table_delete_row", 6079324, 1967),
    ("regular/table_dismiss", 6081291, 1357),
    ("regular/table_edit", 6082648, 1493),
    ("regular/table_freeze_column", 6084141, 605),
    ("regular/table_freeze_column_and_row", 6084746, 590),
    ("regular/table_freeze_column_and_row_dismiss", 6085336, 1291),
    ("regular/table_freeze_column_dismiss", 6086627, 1298),
    ("regular/table_freeze_row", 6087925, 597),
    ("regular/table_freeze_row_dismiss", 6088522, 1299),
    ("regular/table_insert_column", 6089821, 809),
    ("regular/table_insert_row", 6090630, 797),
    ("regular/table_lightning", 6091427, 968),
    ("regular/table_link", 6092395, 1727),
    ("regular/table_lock", 6094122, 1111),
    ("regular/table_move_above", 6095233, 1276),
    ("regular/table_move_below", 6096509, 1256),
    ("regular/table_move_left", 6097765, 1239),
    ("regular/table_move_right", 6099004, 1231),
    ("regular/table_multiple", 6100235, 922),
    ("regular/table_offset", 6101157, 575),
    ("regular/table_offset_add", 6101732, 1146),
    ("regular/table_offset_less_than_or_equal_to", 6102878, 1211),
    ("regular/table_offset_settings", 6104089, 1668),
    ("regular/table_resize_column", 6105757, 1520),
    ("regular/table_resize_row", 6107277, 1543),
    ("regular/table_search", 6108820, 1133),
    ("regular/table_select_range", 6109953, 583),
    ("regular/table_settings", 6110536, 1785),
    ("regular/table_simple", 6112321, 552),
    ("regular/table_simple_checkmark", 6112873, 797),
    ("regular/table_simple_exclude", 6113670, 667),
    ("regular/table_simple_include", 6114337, 776),
    ("regular/table_simple_multiple", 6115113, 877),
    ("regular/table_sparkle", 6115990, 3633),
    ("regular/table_stack_above", 6119623, 687),
    ("regular/table_stack_below", 6120310, 677),
    ("regular/table_stack_left", 6120987, 654),
    ("regular/table_stack_right", 6121641, 645),
    ("regular/table_switch", 6122286, 1763),
    ("regular/tablet", 6124049, 758),
    ("regular/tablet_laptop", 6124807, 1106),
    ("regular/tablet_speaker", 6125913, 2368),
    ("regular/tabs", 6128281, 963),
    ("regular/tag", 6129244, 932),
    ("regular/tag_add", 6130176, 1564),
    ("regular/tag_dismiss", 6131740, 1659),
    ("regular/tag_edit", 6133399, 1319),
    ("regular/tag_error", 6134718, 1555),
    ("regular/tag_lock", 6136273, 1431),
    ("regular/tag_multiple", 6137704, 1382),
    ("regular/tag_off", 6139086, 1310),
    ("regular/tag_percent", 6140396, 1958),
    ("regular/tag_question_mark", 6142354, 2038),
    ("regular/tag_reset", 6144392, 2176),
    ("regular/tag_search", 6146568, 1515),
    ("regular/tap_double", 6148083, 2629),
    ("regular/tap_single", 6150712, 2170),
    ("regular/target", 6152882, 1179),
    ("regular/target_add", 6154061, 1863),
    ("regular/target_arrow", 6155924, 2073),
    ("regular/target_dismiss", 6157997, 2239),
    ("regular/target_edit", 6160236, 1598),
    ("regular/target_sparkle", 6161834, 4023),
    ("regular/task_list_add", 6165857, 2275),
    ("regular/task_list_ltr", 6168132, 1664),
    ("regular/task_list_rtl", 6169796, 1667),
    ("regular/task_list_square_add", 6171463, 1809),
    ("regular/task_list_square_database", 6173272, 1981),
    ("regular/task_list_square_ltr", 6175253, 1436),
    ("regular/task_list_square_person", 6176689, 1763),
    ("regular/task_list_square_rtl", 6178452, 1398),
    ("regular/task_list_square_sparkle", 6179850, 4097),
    ("regular/tasks_app", 6183947, 2177),
    ("regular/teaching", 6186124, 2929),
    ("regular/teardrop_bottom_right", 6189053, 408),
    ("regular/teddy", 6189461, 1964),
    ("regular/temperature", 6191425, 1053),
    ("regular/temperature_degree_celsius", 6192478, 1224),
    ("regular/temperature_degree_fahrenheit", 6193702, 645),
    ("regular/tent", 6194347, 1151),
    ("regular/tetris_app", 6195498, 1712),
    ("regular/text_add_space_after", 6197210, 733),
    ("regular/text_add_space_before", 6197943, 742),
    ("regular/text_add_t", 6198685, 1084),
    ("regular/text_align_center", 6199769, 565),
    ("regular/text_align_center_rotate_270", 6200334, 568),
    ("regular/text_align_center_rotate_90", 6200902, 565),
    ("regular/text_align_distributed", 6201467, 1064),
    ("regular/text_align_distributed_evenly", 6202531, 1052),
    ("regular/text_align_distributed_vertical", 6203583, 1077),
    ("regular/text_align_justify", 6204660, 565),
    ("regular/text_align_justify_low", 6205225, 577),
    ("regular/text_align_justify_low_90", 6205802, 577),
    ("regular/text_align_justify_low_rotate_270", 6206379, 568),
    ("regular/text_align_justify_low_rotate_90", 6206947, 577),
    ("regular/text_align_justify_rotate_270", 6207524, 568),
    ("regular/text_align_justify_rotate_90", 6208092, 565),
    ("regular/text_align_left", 6208657, 565),
    ("regular/text_align_left_rotate_270", 6209222, 573),
    ("regular/text_align_left_rotate_90", 6209795, 565),
    ("regular/text_align_right", 6210360, 571),
    ("regular/text_align_right_rotate_270", 6210931, 568),
    ("regular/text_align_right_rotate_90", 6211499, 571),
    ("regular/text_arrow_down_right_column", 6212070, 1252),
    ("regular/text_bold", 6213322, 732),
    ("regular/text_box_settings", 6214054, 1982),
    ("regular/text_bullet_list", 6216036, 1243),
    ("regular/text_bullet_list_270", 6217279, 1228),
    ("regular/text_bullet_list_90", 6218507, 1378),
    ("regular/text_bullet_list_add", 6219885, 1783),
    ("regular/text_bullet_list_ltr", 6221668, 1243),
    ("regular/text_bullet_list_ltr_90", 6222911, 1378),
    ("regular/text_bullet_list_ltr_rotate_270", 6224289, 1228),
    ("regular/text_bullet_list_rtl", 6225517, 1222),
    ("regular/text_bullet_list_square", 6226739, 1457),
    ("regular/text_bullet_list_square_clock", 6228196, 1532),
    ("regular/text_bullet_list_square_edit", 6229728, 1726),
    ("regular/text_bullet_list_square_sparkle", 6231454, 4205),
    ("regular/text_bullet_list_square_warning", 6235659, 2022),
    ("regular/text_bullet_list_tree", 6237681, 1250),
    ("regular/text_case_lowercase", 6238931, 1430),
    ("regular/text_case_title", 6240361, 998),
    ("regular/text_case_uppercase", 6241359, 997),
    ("regular/text_change_case", 6242356, 1421),
    ("regular/text_clear_formatting", 6243777, 2174),
    ("regular/text_collapse", 6245951, 961),
    ("regular/text_color", 6246912, 939),
    ("regular/text_column_one", 6247851, 703),
    ("regular/text_column_one_narrow", 6248554, 703),
    ("regular/text_column_one_semi_narrow", 6249257, 703),
    ("regular/text_column_one_wide", 6249960, 703),
    ("regular/text_column_one_wide_lightning", 6250663, 1017),
    ("regular/text_column_three", 6251680, 1909),
    ("regular/text_column_two", 6253589, 1296),
    ("regular/text_column_two_left", 6254885, 1276),
    ("regular/text_column_two_right", 6256161, 1296),
    ("regular/text_column_wide", 6257457, 703),
    ("regular/text_continuous", 6258160, 1019),
    ("regular/text_density", 6259179, 936),
    ("regular/text_description", 6260115, 907),
    ("regular/text_description_ltr", 6261022, 907),
    ("regular/text_description_rtl", 6261929, 911),
    ("regular/text_direction_horizontal_left", 6262840, 1344),
    ("regular/text_direction_horizontal_ltr", 6264184, 1335),
    ("regular/text_direction_horizontal_right", 6265519, 1335),
    ("regular/text_direction_horizontal_rtl", 6266854, 1344),
    ("regular/text_direction_rotate_270_right", 6268198, 1353),
    ("regular/text_direction_rotate_315_right", 6269551, 1224),
    ("regular/text_direction_rotate_45_right", 6270775, 1246),
    ("regular/text_direction_rotate_90_left", 6272021, 1342),
    ("regular/text_direction_rotate_90_ltr", 6273363, 1338),
    ("regular/text_direction_rotate_90_right", 6274701, 1338),
    ("regular/text_direction_rotate_90_rtl", 6276039, 1342),
    ("regular/text_direction_vertical", 6277381, 1338),
    ("regular/text_edit_style", 6278719, 1099),
    ("regular/text_effects", 6279818, 1209),
    ("regular/text_effects_sparkle", 6281027, 3961),
    ("regular/text_expand", 6284988, 1087),
    ("regular/text_field", 6286075, 866),
    ("regular/text_first_line", 6286941, 881),
    ("regular/text_font", 6287822, 1514),
    ("regular/text_font_info", 6289336, 1087),
    ("regular/text_font_size", 6290423, 894),
    ("regular/text_font_size_off", 6291317, 1061),
    ("regular/text_footnote", 6292378, 2571),
    ("regular/text_grammar_arrow_left", 6294949, 1518),
    ("regular/text_grammar_arrow_right", 6296467, 1515),
    ("regular/text_grammar_checkmark", 6297982, 1250),
    ("regular/text_grammar_dismiss", 6299232, 1468),
    ("regular/text_grammar_lightning", 6300700, 1082),
    ("regular/text_grammar_settings", 6301782, 1890),
    ("regular/text_grammar_wand", 6303672, 1845),
    ("regular/text_hanging", 6305517, 881),
    ("regular/text_header_1", 6306398, 1098),
    ("regular/text_header_1_lines", 6307496, 1514),
    ("regular/text_header_1_lines_caret", 6309010, 1805),
    ("regular/text_header_2", 6310815, 1047),
    ("regular/text_header_2_lines", 6311862, 1643),
    ("regular/text_header_2_lines_caret", 6313505, 1950),
    ("regular/text_header_3", 6315455, 1405),
    ("regular/text_header_3_lines", 6316860, 1856),
    ("regular/text_header_3_lines_caret", 6318716, 2152),
    ("regular/text_header_4", 6320868, 817),
    ("regular/text_header_4_lines_caret", 6321685, 1602),
    ("regular/text_header_5", 6323287, 1361),
    ("regular/text_header_6", 6324648, 1220),
    ("regular/text_indent_decrease", 6325868, 977),
    ("regular/text_indent_decrease_ltr", 6326845, 977),
    ("regular/text_indent_decrease_ltr_90", 6327822, 944),
    ("regular/text_indent_decrease_ltr_rotate_270", 6328766, 947),
    ("regular/text_indent_decrease_rotate_270", 6329713, 947),
    ("regular/text_indent_decrease_rotate_90", 6330660, 944),
    ("regular/text_indent_decrease_rtl", 6331604, 952),
    ("regular/text_indent_decrease_rtl_90", 6332556, 954),
    ("regular/text_indent_decrease_rtl_rotate_270", 6333510, 956),
    ("regular/text_indent_increase", 6334466, 944),
    ("regular/text_indent_increase_ltr", 6335410, 944),
    ("regular/text_indent_increase_ltr_90", 6336354, 946),
    ("regular/text_indent_increase_ltr_rotate_270", 6337300, 946),
    ("regular/text_indent_increase_rotate_270", 6338246, 946),
    ("regular/text_indent_increase_rotate_90", 6339192, 946),
    ("regular/text_indent_increase_rtl", 6340138, 946),
    ("regular/text_indent_increase_rtl_90", 6341084, 954),
    ("regular/text_indent_increase_rtl_rotate_270", 6342038, 953),
    ("regular/text_italic", 6342991, 476),
    ("regular/text_line_spacing", 6343467, 1431),
    ("regular/text_list_abc_lowercase_ltr", 6344898, 2585),
    ("regular/text_list_abc_uppercase_ltr", 6347483, 2277),
    ("regular/text_list_roman_numeral_lowercase", 6349760, 1381),
    ("regular/text_list_roman_numeral_uppercase", 6351141, 977),
    ("regular/text_more", 6352118, 897),
    ("regular/text_number_format", 6353015, 5865),
    ("regular/text_number_list_ltr", 6358880, 3982),
    ("regular/text_number_list_ltr_90", 6362862, 3837),
    ("regular/text_number_list_ltr_rotate_270", 6366699, 4011),
    ("regular/text_number_list_rotate_270", 6370710, 4038),
    ("regular/text_number_list_rotate_90", 6374748, 3837),
    ("regular/text_number_list_rtl", 6378585, 3888),
    ("regular/text_number_list_rtl_90", 6382473, 3971),
    ("regular/text_number_list_rtl_rotate_270", 6386444, 3950),
    ("regular/text_paragraph", 6390394, 929),
    ("regular/text_paragraph_direction", 6391323, 1368),
    ("regular/text_paragraph_direction_left", 6392691, 901),
    ("regular/text_paragraph_direction_right", 6393592, 901),
    ("regular/text_percent", 6394493, 966),
    ("regular/text_position_behind", 6395459, 896),
    ("regular/text_position_front", 6396355, 912),
    ("regular/text_position_line", 6397267, 844),
    ("regular/text_position_square", 6398111, 1601),
    ("regular/text_position_square_left", 6399712, 1160),
    ("regular/text_position_square_right", 6400872, 1160),
    ("regular/text_position_through", 6402032, 1938),
    ("regular/text_position_tight", 6403970, 1791),
    ("regular/text_position_top_bottom", 6405761, 696),
    ("regular/text_proofing_tools", 6406457, 3491),
    ("regular/text_quote", 6409948, 2182),
    ("regular/text_quote_opening", 6412130, 2297),
    ("regular/text_sort_ascending", 6414427, 1404),
    ("regular/text_sort_descending", 6415831, 1324),
    ("regular/text_strikethrough", 6417155, 1306),
    ("regular/text_subscript", 6418461, 1505),
    ("regular/text_superscript", 6419966, 1508),
    ("regular/text_t", 6421474, 527),
    ("regular/text_underline", 6422001, 737),
    ("regular/text_underline_character_u", 6422738, 543),
    ("regular/text_underline_double", 6423281, 3467),
    ("regular/text_word_count", 6426748, 3254),
    ("regular/text_wrap", 6430002, 934),
    ("regular/text_wrap_off", 6430936, 1325),
    ("regular/textbox", 6432261, 1011),
    ("regular/textbox_align_bottom", 6433272, 772),
    ("regular/textbox_align_bottom_center", 6434044, 772),
    ("regular/textbox_align_bottom_left", 6434816, 772),
    ("regular/textbox_align_bottom_right", 6435588, 776),
    ("regular/textbox_align_bottom_rotate_90", 6436364, 779),
    ("regular/textbox_align_center", 6437143, 762),
    ("regular/textbox_align_middle", 6437905, 762),
    ("regular/textbox_align_middle_left", 6438667, 762),
    ("regular/textbox_align_middle_right", 6439429, 766),
    ("regular/textbox_align_middle_rotate_90", 6440195, 779),
    ("regular/textbox_align_top", 6440974, 759),
    ("regular/textbox_align_top_center", 6441733, 759),
    ("regular/textbox_align_top_left", 6442492, 759),
    ("regular/textbox_align_top_right", 6443251, 763),
    ("regular/textbox_align_top_rotate_90", 6444014, 778),
    ("regular/textbox_checkmark", 6444792, 1457),
    ("regular/textbox_more", 6446249, 1461),
    ("regular/textbox_rotate_90", 6447710, 1047),
    ("regular/textbox_settings", 6448757, 1982),
    ("regular/thinking", 6450739, 1379),
    ("regular/threat_actor", 6452118, 1123),
    ("regular/thumb_dislike", 6453241, 1662),
    ("regular/thumb_like", 6454903, 1592),
    ("regular/thumb_like_dislike", 6456495, 3633),
    ("regular/ticket_diagonal", 6460128, 2079),
    ("regular/ticket_horizontal", 6462207, 1271),
    ("regular/time_and_weather", 6463478, 2873),
    ("regular/time_picker", 6466351, 2278),
    ("regular/timeline", 6468629, 1599),
    ("regular/timer", 6470228, 1025),
    ("regular/timer_10", 6471253, 1762),
    ("regular/timer_2", 6473015, 1658),
    ("regular/timer_3", 6474673, 2878),
    ("regular/timer_off", 6477551, 1659),
    ("regular/toggle_left", 6479210, 531),
    ("regular/toggle_multiple", 6479741, 996),
    ("regular/toggle_right", 6480737, 538),
    ("regular/toolbox", 6481275, 1233),
    ("regular/tooltip_quote", 6482508, 1748),
    ("regular/tooltip_quote_off", 6484256, 1793),
    ("regular/top_speed", 6486049, 1932),
    ("regular/translate", 6487981, 3523),
    ("regular/translate_auto", 6491504, 4339),
    ("regular/translate_off", 6495843, 3424),
    ("regular/transmission", 6499267, 1173),
    ("regular/transparency_square", 6500440, 482),
    ("regular/tray_item_add", 6500922, 1197),
    ("regular/tray_item_remove", 6502119, 1208),
    ("regular/tree_deciduous", 6503327, 1573),
    ("regular/triangle", 6504900, 507),
    ("regular/triangle_down", 6505407, 501),
    ("regular/trophy", 6505908, 1477),
    ("regular/trophy_lock", 6507385, 1909),
    ("regular/trophy_off", 6509294, 1907),
    ("regular/tv", 6511201, 600),
    ("regular/tv_usb", 6511801, 911),
    ("regular/umbrella", 6512712, 2252),
    ("regular/uninstall_app", 6514964, 1377),
    ("regular/usb", 6516341, 1209),
    ("regular/usb_off", 6517550, 1595),
    ("regular/usb_plug", 6519145, 1264),
    ("regular/usb_stick", 6520409, 928),
    ("regular/vault", 6521337, 1557),
    ("regular/vehicle_bicycle", 6522894, 1488),
    ("regular/vehicle_bus", 6524382, 1453),
    ("regular/vehicle_cab", 6525835, 1806),
    ("regular/vehicle_cable_car", 6527641, 1150),
    ("regular/vehicle_car", 6528791, 1904),
    ("regular/vehicle_car_collision", 6530695, 2127),
    ("regular/vehicle_car_parking", 6532822, 1716),
    ("regular/vehicle_car_profile", 6534538, 1404),
    ("regular/vehicle_car_profile_ltr", 6535942, 1404),
    ("regular/vehicle_car_profile_ltr_clock", 6537346, 1652),
    ("regular/vehicle_car_profile_rtl", 6538998, 1402),
    ("regular/vehicle_motorcycle", 6540400, 1889),
    ("regular/vehicle_ship", 6542289, 3152),
    ("regular/vehicle_subway", 6545441, 1383),
    ("regular/vehicle_subway_clock", 6546824, 1478),
    ("regular/vehicle_tractor", 6548302, 1444),
    ("regular/vehicle_truck", 6549746, 1593),
    ("regular/vehicle_truck_bag", 6551339, 2146),
    ("regular/vehicle_truck_checkmark", 6553485, 1845),
    ("regular/vehicle_truck_cube", 6555330, 2294),
    ("regular/vehicle_truck_profile", 6557624, 1382),
    ("regular/video", 6559006, 735),
    ("regular/video_360", 6559741, 1844),
    ("regular/video_add", 6561585, 1328),
    ("regular/video_background_effect", 6562913, 1664),
    ("regular/video_background_effect_horizontal", 6564577, 1624),
    ("regular/video_bluetooth", 6566201, 1685),
    ("regular/video_chat", 6567886, 1503),
    ("regular/video_clip", 6569389, 622),
    ("regular/video_clip_multiple", 6570011, 831),
    ("regular/video_clip_off", 6570842, 954),
    ("regular/video_clip_optimize", 6571796, 1501),
    ("regular/video_clip_wand", 6573297, 1817),
    ("regular/video_link", 6575114, 1702),
    ("regular/video_multiple", 6576816, 1088),
    ("regular/video_off", 6577904, 1054),
    ("regular/video_person", 6578958, 1182),
    ("regular/video_person_call", 6580140, 1733),
    ("regular/video_person_clock", 6581873, 1346),
    ("regular/video_person_off", 6583219, 1391),
    ("regular/video_person_pulse", 6584610, 1809),
    ("regular/video_person_sparkle", 6586419, 3914),
    ("regular/video_person_sparkle_off", 6590333, 4107),
    ("regular/video_person_star", 6594440, 1563),
    ("regular/video_person_star_off", 6596003, 2050),
    ("regular/video_play_pause", 6598053, 1187),
    ("regular/video_prohibited", 6599240, 1171),
    ("regular/video_security", 6600411, 997),
    ("regular/video_settings", 6601408, 1869),
    ("regular/video_short", 6603277, 630),
    ("regular/video_short_multiple", 6603907, 930),
    ("regular/video_switch", 6604837, 2339),
    ("regular/video_usb", 6607176, 1048),
    ("regular/view_desktop", 6608224, 1595),
    ("regular/view_desktop_mobile", 6609819, 1178),
    ("regular/vip", 6610997, 1297),
    ("regular/virtual_network", 6612294, 1272),
    ("regular/voicemail", 6613566, 1099),
    ("regular/voicemail_shield", 6614665, 1617),
    ("regular/vote", 6616282, 1337),
    ("regular/walkie_talkie", 6617619, 1145),
    ("regular/wallet", 6618764, 748),
    ("regular/wallet_credit_card", 6619512, 1047),
    ("regular/wallpaper", 6620559, 1541),
    ("regular/wand", 6622100, 2210),
    ("regular/warning", 6624310, 956),
    ("regular/warning_lock_open", 6625266, 1646),
    ("regular/washer", 6626912, 1179),
    ("regular/water", 6628091, 3087),
    ("regular/weather_blowing_snow", 6631178, 1676),
    ("regular/weather_cloudy", 6632854, 1460),
    ("regular/weather_drizzle", 6634314, 1997),
    ("regular/weather_duststorm", 6636311, 2138),
    ("regular/weather_fog", 6638449, 1440),
    ("regular/weather_hail_day", 6639889, 2885),
    ("regular/weather_hail_night", 6642774, 2081),
    ("regular/weather_haze", 6644855, 3391),
    ("regular/weather_humidity", 6648246, 1076),
    ("regular/weather_moon", 6649322, 831),
    ("regular/weather_moon_off", 6650153, 1126),
    ("regular/weather_partly_cloudy_day", 6651279, 2405),
    ("regular/weather_partly_cloudy_night", 6653684, 1702),
    ("regular/weather_rain", 6655386, 1372),
    ("regular/weather_rain_showers_day", 6656758, 2849),
    ("regular/weather_rain_showers_night", 6659607, 2142),
    ("regular/weather_rain_snow", 6661749, 1876),
    ("regular/weather_snow", 6663625, 1956),
    ("regular/weather_snow_shower_day", 6665581, 3427),
    ("regular/weather_snow_shower_night", 6669008, 2721),
    ("regular/weather_snowflake", 6671729, 1485),
    ("regular/weather_squalls", 6673214, 1363),
    ("regular/weather_sunny", 6674577, 1930),
    ("regular/weather_sunny_high", 6676507, 3094),
    ("regular/weather_sunny_low", 6679601, 1485),
    ("regular/weather_thunderstorm", 6681086, 2159),
    ("regular/web_asset", 6683245, 598),
    ("regular/wheelchair_access", 6683843, 1822),
    ("regular/whiteboard", 6685665, 1827),
    ("regular/whiteboard_off", 6687492, 2124),
    ("regular/wifi_1", 6689616, 1816),
    ("regular/wifi_2", 6691432, 1316),
    ("regular/wifi_3", 6692748, 830),
    ("regular/wifi_4", 6693578, 338),
    ("regular/wifi_lock", 6693916, 2095),
    ("regular/wifi_off", 6696011, 2116),
    ("regular/wifi_warning", 6698127, 2165),
    ("regular/window", 6700292, 470),
    ("regular/window_ad", 6700762, 657),
    ("regular/window_apps", 6701419, 945),
    ("regular/window_arrow_up", 6702364, 995),
    ("regular/window_brush", 6703359, 1787),
    ("regular/window_database", 6705146, 1409),
    ("regular/window_dev_tools", 6706555, 1659),
    ("regular/window_fingerprint", 6708214, 1935),
    ("regular/window_multiple", 6710149, 777),
    ("regular/window_multiple_off", 6710926, 1354),
    ("regular/window_new", 6712280, 1035),
    ("regular/window_new_rotate_180", 6713315, 1037),
    ("regular/window_shield", 6714352, 875),
    ("regular/window_text", 6715227, 1239),
    ("regular/window_wrench", 6716466, 1399),
    ("regular/work_iq", 6717865, 2187),
    ("regular/wrench", 6720052, 1388),
    ("regular/wrench_screwdriver", 6721440, 1873),
    ("regular/wrench_settings", 6723313, 2433),
    ("regular/xbox_console", 6725746, 513),
    ("regular/xbox_controller", 6726259, 2273),
    ("regular/xbox_controller_error", 6728532, 2429),
    ("regular/xray", 6730961, 1572),
    ("regular/zoom_fit", 6732533, 2010),
    ("regular/zoom_in", 6734543, 894),
    ("regular/zoom_out", 6735437, 724),
];

/// Distinct icon names (sorted; metadata only).
pub const NAMES: &[&str] = &[
    "access_time",
    "accessibility",
    "accessibility_checkmark",
    "accessibility_error",
    "accessibility_more",
    "accessibility_question_mark",
    "add",
    "add_circle",
    "add_square",
    "add_square_multiple",
    "add_starburst",
    "add_subtract_circle",
    "agents",
    "agents_add",
    "agents_person",
    "agents_sync",
    "airplane",
    "airplane_landing",
    "airplane_take_off",
    "album",
    "album_add",
    "album_subtract",
    "alert",
    "alert_badge",
    "alert_off",
    "alert_on",
    "alert_snooze",
    "alert_urgent",
    "align_bottom",
    "align_center_horizontal",
    "align_center_vertical",
    "align_left",
    "align_right",
    "align_space_evenly_horizontal",
    "align_space_evenly_vertical",
    "align_straighten",
    "align_top",
    "animal_cat",
    "animal_dog",
    "animal_paw_print",
    "animal_rabbit",
    "animal_turtle",
    "app_folder",
    "app_generic",
    "app_recent",
    "app_store",
    "app_title",
    "approvals_app",
    "apps",
    "apps_add_in",
    "apps_add_in_off",
    "apps_list",
    "apps_list_detail",
    "archive",
    "archive_arrow_back",
    "archive_clock",
    "archive_multiple",
    "archive_settings",
    "arrow_autofit_content",
    "arrow_autofit_down",
    "arrow_autofit_height",
    "arrow_autofit_height_dotted",
    "arrow_autofit_height_in",
    "arrow_autofit_up",
    "arrow_autofit_width",
    "arrow_autofit_width_dotted",
    "arrow_between_down",
    "arrow_bidirectional_left_right",
    "arrow_bidirectional_up_down",
    "arrow_bounce",
    "arrow_circle_down",
    "arrow_circle_down_double",
    "arrow_circle_down_right",
    "arrow_circle_down_split",
    "arrow_circle_left",
    "arrow_circle_right",
    "arrow_circle_up",
    "arrow_circle_up_left",
    "arrow_circle_up_right",
    "arrow_circle_up_sparkle",
    "arrow_clockwise",
    "arrow_clockwise_dashes",
    "arrow_clockwise_dashes_settings",
    "arrow_collapse_all",
    "arrow_counterclockwise",
    "arrow_counterclockwise_dashes",
    "arrow_counterclockwise_info",
    "arrow_curve_down_left",
    "arrow_down",
    "arrow_down_exclamation",
    "arrow_down_left",
    "arrow_down_right",
    "arrow_download",
    "arrow_download_off",
    "arrow_enter_left",
    "arrow_enter_up",
    "arrow_exit",
    "arrow_expand",
    "arrow_expand_all",
    "arrow_export",
    "arrow_export_ltr",
    "arrow_export_rtl",
    "arrow_export_up",
    "arrow_fit",
    "arrow_fit_in",
    "arrow_flow_diagonal_up_right",
    "arrow_flow_square_multiple",
    "arrow_flow_up_right",
    "arrow_flow_up_right_rectangle_multiple",
    "arrow_forward",
    "arrow_forward_down_lightning",
    "arrow_forward_down_person",
    "arrow_hook_down_left",
    "arrow_hook_down_right",
    "arrow_hook_up_left",
    "arrow_hook_up_right",
    "arrow_import",
    "arrow_left",
    "arrow_maximize",
    "arrow_maximize_top_left_bottom_right",
    "arrow_maximize_vertical",
    "arrow_minimize",
    "arrow_minimize_top_left_bottom_right",
    "arrow_minimize_vertical",
    "arrow_move",
    "arrow_next",
    "arrow_outline_down_left",
    "arrow_outline_up_right",
    "arrow_paragraph",
    "arrow_previous",
    "arrow_redo",
    "arrow_repeat_1",
    "arrow_repeat_all",
    "arrow_repeat_all_off",
    "arrow_reply",
    "arrow_reply_all",
    "arrow_reply_down",
    "arrow_reset",
    "arrow_right",
    "arrow_rotate_clockwise",
    "arrow_rotate_counterclockwise",
    "arrow_routing",
    "arrow_routing_rectangle_multiple",
    "arrow_shuffle",
    "arrow_shuffle_off",
    "arrow_sort",
    "arrow_sort_down",
    "arrow_sort_down_lines",
    "arrow_sort_up",
    "arrow_sort_up_lines",
    "arrow_split",
    "arrow_square_down",
    "arrow_square_up_right",
    "arrow_step_in",
    "arrow_step_in_diagonal_down_left",
    "arrow_step_in_left",
    "arrow_step_in_right",
    "arrow_step_out",
    "arrow_swap",
    "arrow_sync",
    "arrow_sync_checkmark",
    "arrow_sync_circle",
    "arrow_sync_dismiss",
    "arrow_trending",
    "arrow_trending_checkmark",
    "arrow_trending_down",
    "arrow_trending_lines",
    "arrow_trending_settings",
    "arrow_trending_sparkle",
    "arrow_trending_text",
    "arrow_trending_wrench",
    "arrow_turn_bidirectional_down_right",
    "arrow_turn_right",
    "arrow_undo",
    "arrow_up",
    "arrow_up_exclamation",
    "arrow_up_left",
    "arrow_up_right",
    "arrow_up_right_dashes",
    "arrow_up_square_settings",
    "arrow_upload",
    "arrows_bidirectional",
    "attach",
    "attach_arrow_right",
    "attach_text",
    "auto_fit_height",
    "auto_fit_width",
    "autocorrect",
    "autopilot",
    "autopilot_face",
    "autosum",
    "backpack",
    "backpack_add",
    "backspace",
    "badge",
    "balloon",
    "barcode_scanner",
    "barcode_scanner_add",
    "barcode_scanner_dismiss",
    "battery_0",
    "battery_1",
    "battery_10",
    "battery_2",
    "battery_3",
    "battery_4",
    "battery_5",
    "battery_6",
    "battery_7",
    "battery_8",
    "battery_9",
    "battery_charge",
    "battery_checkmark",
    "battery_saver",
    "battery_warning",
    "beach",
    "beaker",
    "beaker_add",
    "beaker_dismiss",
    "beaker_edit",
    "bed",
    "bench",
    "bin_full",
    "bin_recycle",
    "bin_recycle_full",
    "binder_triangle",
    "bluetooth",
    "bluetooth_connected",
    "bluetooth_disabled",
    "bluetooth_searching",
    "blur",
    "board",
    "board_heart",
    "board_split",
    "book",
    "book_add",
    "book_arrow_clockwise",
    "book_clock",
    "book_coins",
    "book_compass",
    "book_contacts",
    "book_database",
    "book_exclamation_mark",
    "book_globe",
    "book_information",
    "book_letter",
    "book_number",
    "book_open",
    "book_open_globe",
    "book_open_lightbulb",
    "book_open_microphone",
    "book_pulse",
    "book_question_mark",
    "book_question_mark_rtl",
    "book_search",
    "book_star",
    "book_theta",
    "book_toolbox",
    "bookmark",
    "bookmark_add",
    "bookmark_multiple",
    "bookmark_off",
    "bookmark_search",
    "border_all",
    "border_bottom",
    "border_bottom_double",
    "border_bottom_thick",
    "border_inside",
    "border_left",
    "border_left_right",
    "border_none",
    "border_outside",
    "border_outside_thick",
    "border_right",
    "border_top",
    "border_top_bottom",
    "border_top_bottom_double",
    "border_top_bottom_thick",
    "bot",
    "bot_add",
    "bot_sparkle",
    "bow_tie",
    "bowl_chopsticks",
    "bowl_salad",
    "box",
    "box_arrow_left",
    "box_arrow_up",
    "box_checkmark",
    "box_dismiss",
    "box_edit",
    "box_multiple",
    "box_multiple_arrow_left",
    "box_multiple_arrow_right",
    "box_multiple_checkmark",
    "box_multiple_search",
    "box_search",
    "box_toolbox",
    "braces",
    "braces_variable",
    "brain",
    "brain_circuit",
    "brain_sparkle",
    "branch",
    "branch_compare",
    "branch_fork",
    "branch_fork_hint",
    "branch_fork_link",
    "breakout_room",
    "briefcase",
    "briefcase_medical",
    "briefcase_off",
    "briefcase_person",
    "briefcase_search",
    "brightness_high",
    "brightness_low",
    "broad_activity_feed",
    "broom",
    "bug",
    "building",
    "building_bank",
    "building_bank_link",
    "building_bank_toolbox",
    "building_cloud",
    "building_desktop",
    "building_factory",
    "building_government",
    "building_government_search",
    "building_home",
    "building_lighthouse",
    "building_mosque",
    "building_multiple",
    "building_people",
    "building_retail",
    "building_retail_money",
    "building_retail_more",
    "building_retail_shield",
    "building_retail_toolbox",
    "building_shop",
    "building_skyscraper",
    "building_swap",
    "building_townhouse",
    "calculator",
    "calculator_arrow_clockwise",
    "calculator_multiple",
    "calendar",
    "calendar_3_day",
    "calendar_add",
    "calendar_agenda",
    "calendar_agenda_clock",
    "calendar_arrow_counterclockwise",
    "calendar_arrow_down",
    "calendar_arrow_repeat_all",
    "calendar_arrow_right",
    "calendar_assistant",
    "calendar_cancel",
    "calendar_chat",
    "calendar_checkmark",
    "calendar_checkmark_center",
    "calendar_checkmark_sparkle",
    "calendar_clock",
    "calendar_data_bar",
    "calendar_date",
    "calendar_day",
    "calendar_edit",
    "calendar_empty",
    "calendar_error",
    "calendar_eye",
    "calendar_link",
    "calendar_lock",
    "calendar_ltr",
    "calendar_month",
    "calendar_multiple",
    "calendar_note",
    "calendar_person",
    "calendar_play",
    "calendar_question_mark",
    "calendar_record",
    "calendar_reply",
    "calendar_rtl",
    "calendar_settings",
    "calendar_shield",
    "calendar_sparkle",
    "calendar_star",
    "calendar_sync",
    "calendar_template",
    "calendar_today",
    "calendar_toolbox",
    "calendar_video",
    "calendar_week_numbers",
    "calendar_week_start",
    "calendar_work_week",
    "call",
    "call_add",
    "call_checkmark",
    "call_chevron_down",
    "call_dismiss",
    "call_end",
    "call_forward",
    "call_inbound",
    "call_missed",
    "call_outbound",
    "call_park",
    "call_pause",
    "call_prohibited",
    "call_rectangle_landscape",
    "call_square",
    "call_transfer",
    "call_warning",
    "calligraphy_pen",
    "camera",
    "camera_add",
    "camera_arrow_up",
    "camera_dome",
    "camera_off",
    "camera_sparkles",
    "camera_switch",
    "card_ui",
    "card_ui_info",
    "card_ui_portrait_flip",
    "caret_down",
    "caret_down_right",
    "caret_left",
    "caret_right",
    "caret_up",
    "cart",
    "cast",
    "cast_multiple",
    "catch_up",
    "cellular_3g",
    "cellular_4g",
    "cellular_5g",
    "cellular_data_1",
    "cellular_data_2",
    "cellular_data_3",
    "cellular_data_4",
    "cellular_data_5",
    "cellular_off",
    "cellular_warning",
    "center_horizontal",
    "center_vertical",
    "certificate",
    "certificate_off",
    "channel",
    "channel_add",
    "channel_alert",
    "channel_arrow_left",
    "channel_arrow_right",
    "channel_dismiss",
    "channel_share",
    "channel_subtract",
    "chart_multiple",
    "chart_person",
    "chat",
    "chat_add",
    "chat_arrow_back_down",
    "chat_bubbles_question",
    "chat_checkmark",
    "chat_cursor",
    "chat_dismiss",
    "chat_empty",
    "chat_help",
    "chat_hint_half",
    "chat_history",
    "chat_lock",
    "chat_multiple",
    "chat_multiple_checkmark",
    "chat_multiple_heart",
    "chat_multiple_minus",
    "chat_multiple_person",
    "chat_off",
    "chat_settings",
    "chat_sparkle",
    "chat_video",
    "chat_warning",
    "check",
    "checkbox_1",
    "checkbox_2",
    "checkbox_arrow_right",
    "checkbox_checked",
    "checkbox_indeterminate",
    "checkbox_person",
    "checkbox_unchecked",
    "checkbox_warning",
    "checkmark",
    "checkmark_circle",
    "checkmark_circle_hint",
    "checkmark_circle_sparkle",
    "checkmark_circle_square",
    "checkmark_circle_warning",
    "checkmark_lock",
    "checkmark_square",
    "checkmark_starburst",
    "checkmark_underline_circle",
    "chess",
    "chevron_circle_down",
    "chevron_circle_left",
    "chevron_circle_right",
    "chevron_circle_up",
    "chevron_down",
    "chevron_down_up",
    "chevron_left",
    "chevron_right",
    "chevron_up",
    "chevron_up_down",
    "circle",
    "circle_edit",
    "circle_half_fill",
    "circle_highlight",
    "circle_hint",
    "circle_hint_cursor",
    "circle_hint_dismiss",
    "circle_hint_half_vertical",
    "circle_image",
    "circle_line",
    "circle_multiple_concentric",
    "circle_multiple_concentric_dashes",
    "circle_multiple_hint_checkmark",
    "circle_off",
    "circle_shadow",
    "circle_small",
    "circle_sparkle",
    "city",
    "class",
    "classification",
    "clear_formatting",
    "clipboard",
    "clipboard_3_day",
    "clipboard_arrow_right",
    "clipboard_brush",
    "clipboard_chat_empty",
    "clipboard_checkmark",
    "clipboard_clock",
    "clipboard_code",
    "clipboard_data_bar",
    "clipboard_day",
    "clipboard_error",
    "clipboard_heart",
    "clipboard_image",
    "clipboard_letter",
    "clipboard_link",
    "clipboard_markdown",
    "clipboard_math_formula",
    "clipboard_month",
    "clipboard_more",
    "clipboard_number_123",
    "clipboard_off",
    "clipboard_paste",
    "clipboard_pulse",
    "clipboard_search",
    "clipboard_settings",
    "clipboard_task",
    "clipboard_task_add",
    "clipboard_task_list_ltr",
    "clipboard_task_list_rtl",
    "clipboard_text_edit",
    "clipboard_text_ltr",
    "clipboard_text_rtl",
    "clock",
    "clock_alarm",
    "clock_arrow_download",
    "clock_bill",
    "clock_dismiss",
    "clock_lock",
    "clock_pause",
    "clock_sparkle",
    "clock_toolbox",
    "clock_warning",
    "closed_caption",
    "closed_caption_off",
    "clothes_hanger",
    "cloud",
    "cloud_add",
    "cloud_archive",
    "cloud_arrow_down",
    "cloud_arrow_right",
    "cloud_arrow_up",
    "cloud_beaker",
    "cloud_bidirectional",
    "cloud_checkmark",
    "cloud_cube",
    "cloud_desktop",
    "cloud_dismiss",
    "cloud_edit",
    "cloud_error",
    "cloud_flow",
    "cloud_link",
    "cloud_off",
    "cloud_swap",
    "cloud_sync",
    "cloud_words",
    "clover",
    "code",
    "code_block",
    "code_block_edit",
    "code_circle",
    "code_off",
    "coin_multiple",
    "coin_stack",
    "collections",
    "collections_add",
    "collections_empty",
    "color",
    "color_background",
    "color_background_accent",
    "color_fill",
    "color_fill_accent",
    "color_line",
    "color_line_accent",
    "color_off",
    "column",
    "column_edit",
    "column_triple",
    "column_triple_edit",
    "comma",
    "comment",
    "comment_add",
    "comment_arrow_left",
    "comment_arrow_right",
    "comment_badge",
    "comment_checkmark",
    "comment_dismiss",
    "comment_edit",
    "comment_error",
    "comment_lightning",
    "comment_link",
    "comment_mention",
    "comment_multiple",
    "comment_multiple_checkmark",
    "comment_multiple_link",
    "comment_note",
    "comment_off",
    "comment_quote",
    "comment_text",
    "communication",
    "communication_person",
    "communication_shield",
    "compass_northwest",
    "compass_true_north",
    "component_2_double_tap_swipe_down",
    "component_2_double_tap_swipe_up",
    "compose",
    "conference_room",
    "conference_room_sparkle",
    "connected",
    "connector",
    "contact_card",
    "contact_card_generic",
    "contact_card_group",
    "contact_card_ribbon",
    "content_settings",
    "content_view",
    "content_view_gallery",
    "content_view_gallery_lightning",
    "contract_down_left",
    "contract_up_right",
    "control_button",
    "convert_range",
    "cookies",
    "copy",
    "copy_add",
    "copy_arrow_right",
    "copy_select",
    "couch",
    "counter",
    "cowork",
    "credit_card_clock",
    "credit_card_person",
    "credit_card_toolbox",
    "crop",
    "crop_arrow_rotate",
    "crop_interim",
    "crop_interim_off",
    "crop_sparkle",
    "crown",
    "crown_subtract",
    "cube",
    "cube_checkmark",
    "cube_multiple",
    "cube_quick",
    "cube_sync",
    "cube_tree",
    "currency_dollar_euro",
    "currency_dollar_rupee",
    "cursor",
    "cursor_click",
    "cursor_hover",
    "cursor_hover_off",
    "cut",
    "dark_theme",
    "data_area",
    "data_bar_horizontal",
    "data_bar_vertical",
    "data_bar_vertical_add",
    "data_bar_vertical_arrow_down",
    "data_bar_vertical_ascending",
    "data_bar_vertical_edit",
    "data_bar_vertical_star",
    "data_funnel",
    "data_histogram",
    "data_line",
    "data_pie",
    "data_scatter",
    "data_sunburst",
    "data_treemap",
    "data_trending",
    "data_usage",
    "data_usage_checkmark",
    "data_usage_edit",
    "data_usage_settings",
    "data_usage_sparkle",
    "data_usage_toolbox",
    "data_waterfall",
    "data_whisker",
    "database",
    "database_arrow_right",
    "database_checkmark",
    "database_link",
    "database_person",
    "database_search",
    "database_settings",
    "database_switch",
    "decimal_arrow_left",
    "decimal_arrow_right",
    "delete",
    "delete_dismiss",
    "delete_off",
    "dentist",
    "design_ideas",
    "desk",
    "desk_checkmark",
    "desk_multiple",
    "desk_multiple_checkmark",
    "desk_sparkle",
    "desktop",
    "desktop_arrow_down",
    "desktop_arrow_down_off",
    "desktop_arrow_right",
    "desktop_checkmark",
    "desktop_cursor",
    "desktop_edit",
    "desktop_flow",
    "desktop_keyboard",
    "desktop_mac",
    "desktop_off",
    "desktop_pulse",
    "desktop_signal",
    "desktop_speaker",
    "desktop_speaker_off",
    "desktop_sync",
    "desktop_toolbox",
    "desktop_tower",
    "developer_board",
    "developer_board_search",
    "device_eq",
    "device_meeting_room",
    "device_meeting_room_all_in_one",
    "device_meeting_room_bar",
    "device_meeting_room_remote",
    "diagram",
    "dialpad",
    "dialpad_off",
    "dialpad_question_mark",
    "diamond",
    "diamond_dismiss",
    "diamond_link",
    "directions",
    "dishwasher",
    "dismiss",
    "dismiss_circle",
    "dismiss_square",
    "diversity",
    "divider_short",
    "divider_tall",
    "dock",
    "dock_row",
    "doctor",
    "document",
    "document_100",
    "document_add",
    "document_arrow_down",
    "document_arrow_down_off",
    "document_arrow_left",
    "document_arrow_right",
    "document_arrow_up",
    "document_border",
    "document_border_print",
    "document_briefcase",
    "document_bullet_list",
    "document_bullet_list_arrow_left",
    "document_bullet_list_clock",
    "document_bullet_list_cube",
    "document_bullet_list_multiple",
    "document_bullet_list_off",
    "document_catch_up",
    "document_checkmark",
    "document_chevron_double",
    "document_copy",
    "document_css",
    "document_csv",
    "document_cube",
    "document_data",
    "document_data_link",
    "document_data_lock",
    "document_database",
    "document_dismiss",
    "document_edit",
    "document_endnote",
    "document_error",
    "document_fit",
    "document_flowchart",
    "document_folder",
    "document_footer",
    "document_footer_dismiss",
    "document_globe",
    "document_header",
    "document_header_arrow_down",
    "document_header_dismiss",
    "document_header_footer",
    "document_heart",
    "document_heart_pulse",
    "document_javascript",
    "document_landscape",
    "document_landscape_data",
    "document_landscape_split",
    "document_landscape_split_hint",
    "document_lightning",
    "document_link",
    "document_lock",
    "document_margins",
    "document_mention",
    "document_multiple",
    "document_multiple_percent",
    "document_multiple_prohibited",
    "document_one_page",
    "document_one_page_add",
    "document_one_page_columns",
    "document_one_page_link",
    "document_one_page_multiple",
    "document_one_page_multiple_sparkle",
    "document_one_page_sparkle",
    "document_page_bottom_center",
    "document_page_bottom_left",
    "document_page_bottom_right",
    "document_page_break",
    "document_page_number",
    "document_page_top_center",
    "document_page_top_left",
    "document_page_top_right",
    "document_pdf",
    "document_percent",
    "document_pill",
    "document_print",
    "document_prohibited",
    "document_question_mark",
    "document_queue",
    "document_queue_add",
    "document_queue_multiple",
    "document_ribbon",
    "document_save",
    "document_search",
    "document_signature",
    "document_sparkle",
    "document_split_hint",
    "document_split_hint_off",
    "document_square",
    "document_sync",
    "document_table",
    "document_table_arrow_right",
    "document_table_checkmark",
    "document_table_cube",
    "document_table_search",
    "document_table_truck",
    "document_target",
    "document_text",
    "document_text_clock",
    "document_text_extract",
    "document_text_link",
    "document_text_toolbox",
    "document_toolbox",
    "document_width",
    "document_word",
    "door",
    "door_add",
    "door_arrow_left",
    "door_tag",
    "double_swipe_down",
    "double_swipe_up",
    "double_tap_swipe_down",
    "double_tap_swipe_up",
    "drafts",
    "drag",
    "draw_image",
    "draw_shape",
    "draw_text",
    "drawer",
    "drawer_add",
    "drawer_arrow_download",
    "drawer_dismiss",
    "drawer_play",
    "drawer_subtract",
    "drink_beer",
    "drink_coffee",
    "drink_margarita",
    "drink_to_go",
    "drink_wine",
    "drive_train",
    "drop",
    "dual_screen",
    "dual_screen_add",
    "dual_screen_arrow_right",
    "dual_screen_arrow_up",
    "dual_screen_clock",
    "dual_screen_closed_alert",
    "dual_screen_desktop",
    "dual_screen_dismiss",
    "dual_screen_group",
    "dual_screen_header",
    "dual_screen_lock",
    "dual_screen_mirror",
    "dual_screen_pagination",
    "dual_screen_settings",
    "dual_screen_span",
    "dual_screen_speaker",
    "dual_screen_status_bar",
    "dual_screen_tablet",
    "dual_screen_update",
    "dual_screen_vertical_scroll",
    "dual_screen_vibrate",
    "dumbbell",
    "dust",
    "earth",
    "earth_leaf",
    "edit",
    "edit_arrow_back",
    "edit_line_horizontal_3",
    "edit_lock",
    "edit_off",
    "edit_person",
    "edit_prohibited",
    "edit_settings",
    "elevator",
    "emoji",
    "emoji_add",
    "emoji_angry",
    "emoji_edit",
    "emoji_hand",
    "emoji_hint",
    "emoji_laugh",
    "emoji_meh",
    "emoji_meme",
    "emoji_multiple",
    "emoji_sad",
    "emoji_sad_slight",
    "emoji_smile_slight",
    "emoji_sparkle",
    "emoji_surprise",
    "engine",
    "equal_circle",
    "equal_off",
    "eraser",
    "eraser_medium",
    "eraser_segment",
    "eraser_small",
    "eraser_tool",
    "error_circle",
    "error_circle_hint",
    "expand_up_left",
    "expand_up_right",
    "extended_dock",
    "eye",
    "eye_circle",
    "eye_lines",
    "eye_off",
    "eye_tracking",
    "eye_tracking_off",
    "eyedropper",
    "eyedropper_off",
    "f_stop",
    "fast_acceleration",
    "fast_forward",
    "feed",
    "filmstrip",
    "filmstrip_arrow_up",
    "filmstrip_globe",
    "filmstrip_image",
    "filmstrip_play",
    "filmstrip_split",
    "filter",
    "filter_add",
    "filter_dismiss",
    "filter_sync",
    "fingerprint",
    "fire",
    "fireplace",
    "fixed_width",
    "flag",
    "flag_clock",
    "flag_off",
    "flag_pride",
    "flag_pride_intersex_inclusive_progress",
    "flag_pride_philadelphia",
    "flag_pride_progress",
    "flash",
    "flash_auto",
    "flash_checkmark",
    "flash_flow",
    "flash_off",
    "flash_settings",
    "flash_sparkle",
    "flashlight",
    "flashlight_off",
    "flip_horizontal",
    "flip_vertical",
    "flow",
    "flow_arrow",
    "flow_dot",
    "flow_sparkle",
    "flowchart",
    "flowchart_circle",
    "fluent",
    "fluid",
    "folder",
    "folder_add",
    "folder_arrow_left",
    "folder_arrow_right",
    "folder_arrow_up",
    "folder_dismiss",
    "folder_document",
    "folder_globe",
    "folder_lightning",
    "folder_link",
    "folder_mail",
    "folder_multiple",
    "folder_open",
    "folder_open_down",
    "folder_open_vertical",
    "folder_people",
    "folder_person",
    "folder_prohibited",
    "folder_search",
    "folder_swap",
    "folder_sync",
    "folder_zip",
    "font_decrease",
    "font_increase",
    "font_space_tracking_in",
    "font_space_tracking_out",
    "food",
    "food_apple",
    "food_cake",
    "food_carrot",
    "food_chicken_leg",
    "food_egg",
    "food_fish",
    "food_grains",
    "food_pizza",
    "food_toast",
    "form",
    "form_multiple",
    "form_multiple_collection",
    "form_new",
    "fps_120",
    "fps_240",
    "fps_30",
    "fps_60",
    "fps_960",
    "frame",
    "full_screen_maximize",
    "full_screen_minimize",
    "games",
    "gantt_chart",
    "gas",
    "gas_pump",
    "gauge",
    "gauge_rotate_0",
    "gauge_rotate_315",
    "gavel",
    "gesture",
    "gif",
    "gift",
    "gift_card",
    "gift_card_add",
    "gift_card_arrow_right",
    "gift_card_money",
    "gift_card_multiple",
    "gift_open",
    "glance",
    "glance_horizontal",
    "glance_horizontal_sparkles",
    "glasses",
    "glasses_off",
    "globe",
    "globe_add",
    "globe_arrow_forward",
    "globe_arrow_up",
    "globe_clock",
    "globe_desktop",
    "globe_error",
    "globe_location",
    "globe_off",
    "globe_person",
    "globe_prohibited",
    "globe_search",
    "globe_shield",
    "globe_surface",
    "globe_sync",
    "globe_video",
    "globe_warning",
    "grid",
    "grid_circles",
    "grid_dots",
    "group",
    "group_dismiss",
    "group_list",
    "group_return",
    "guardian",
    "guest",
    "guest_add",
    "guitar",
    "hand_draw",
    "hand_left",
    "hand_left_chat",
    "hand_multiple",
    "hand_multiple_stack",
    "hand_point",
    "hand_right",
    "hand_right_off",
    "hand_wave",
    "handshake",
    "haptic_strong",
    "haptic_weak",
    "hard_drive",
    "hard_drive_call",
    "hat_graduation",
    "hat_graduation_add",
    "hat_graduation_sparkle",
    "hd",
    "hd_off",
    "hdr",
    "hdr_off",
    "headphones",
    "headphones_sound_wave",
    "headset",
    "headset_add",
    "headset_vr",
    "headset_vr_off",
    "heart",
    "heart_broken",
    "heart_circle",
    "heart_circle_hint",
    "heart_off",
    "heart_pulse",
    "hexagon",
    "hexagon_sparkle",
    "hexagon_three",
    "highlight",
    "highlight_accent",
    "highway",
    "history",
    "history_dismiss",
    "home",
    "home_add",
    "home_checkmark",
    "home_database",
    "home_empty",
    "home_garage",
    "home_heart",
    "home_money",
    "home_more",
    "home_person",
    "home_split",
    "hourglass",
    "hourglass_half",
    "hourglass_one_quarter",
    "hourglass_three_quarter",
    "icons",
    "image",
    "image_add",
    "image_alt_text",
    "image_arrow_back",
    "image_arrow_counterclockwise",
    "image_arrow_forward",
    "image_border",
    "image_circle",
    "image_copy",
    "image_edit",
    "image_globe",
    "image_multiple",
    "image_off",
    "image_prohibited",
    "image_reflection",
    "image_search",
    "image_shadow",
    "image_sparkle",
    "image_split",
    "image_table",
    "immersive_reader",
    "important",
    "incognito",
    "info",
    "info_sparkle",
    "ink_stroke",
    "ink_stroke_arrow_down",
    "ink_stroke_arrow_up_down",
    "inking_tool",
    "inking_tool_accent",
    "inprivate_account",
    "ios_arrow",
    "ios_arrow_ltr",
    "ios_arrow_rtl",
    "iot",
    "iot_alert",
    "item_compare",
    "javascript",
    "key",
    "key_command",
    "key_multiple",
    "key_reset",
    "keyboard",
    "keyboard_123",
    "keyboard_dock",
    "keyboard_layout_float",
    "keyboard_layout_one_handed_left",
    "keyboard_layout_resize",
    "keyboard_layout_split",
    "keyboard_off",
    "keyboard_shift",
    "keyboard_shift_uppercase",
    "keyboard_tab",
    "kiosk",
    "laptop",
    "laptop_briefcase",
    "laptop_multiple",
    "laptop_off",
    "laptop_person",
    "laptop_settings",
    "lasso",
    "launcher_settings",
    "layer",
    "layer_diagonal",
    "layer_diagonal_add",
    "layer_diagonal_person",
    "layer_diagonal_sparkle",
    "layout_add_above",
    "layout_add_below",
    "layout_cell_four",
    "layout_cell_four_focus_bottom_left",
    "layout_cell_four_focus_bottom_right",
    "layout_cell_four_focus_top_left",
    "layout_cell_four_focus_top_right",
    "layout_column_four",
    "layout_column_four_focus_center_left",
    "layout_column_four_focus_center_right",
    "layout_column_four_focus_left",
    "layout_column_four_focus_right",
    "layout_column_one_third_left",
    "layout_column_one_third_right",
    "layout_column_one_third_right_hint",
    "layout_column_three",
    "layout_column_three_focus_center",
    "layout_column_three_focus_left",
    "layout_column_three_focus_right",
    "layout_column_two",
    "layout_column_two_edit",
    "layout_column_two_focus_left",
    "layout_column_two_focus_right",
    "layout_column_two_split_left",
    "layout_column_two_split_left_focus_bottom_left",
    "layout_column_two_split_left_focus_right",
    "layout_column_two_split_left_focus_top_left",
    "layout_column_two_split_right",
    "layout_column_two_split_right_focus_bottom_right",
    "layout_column_two_split_right_focus_left",
    "layout_column_two_split_right_focus_top_right",
    "layout_dynamic",
    "layout_infographic",
    "layout_row_four",
    "layout_row_four_focus_bottom",
    "layout_row_four_focus_center_bottom",
    "layout_row_four_focus_center_top",
    "layout_row_four_focus_top",
    "layout_row_three",
    "layout_row_three_focus_bottom",
    "layout_row_three_focus_center",
    "layout_row_three_focus_top",
    "layout_row_two",
    "layout_row_two_focus_bottom",
    "layout_row_two_focus_top",
    "layout_row_two_settings",
    "layout_row_two_split_bottom",
    "layout_row_two_split_bottom_focus_bottom_left",
    "layout_row_two_split_bottom_focus_bottom_right",
    "layout_row_two_split_bottom_focus_top",
    "layout_row_two_split_top",
    "layout_row_two_split_top_focus_bottom",
    "layout_row_two_split_top_focus_top_left",
    "layout_row_two_split_top_focus_top_right",
    "leaf_one",
    "leaf_three",
    "leaf_two",
    "learning_app",
    "library",
    "lightbulb",
    "lightbulb_checkmark",
    "lightbulb_circle",
    "lightbulb_filament",
    "lightbulb_person",
    "lightbulb_pulse",
    "lightbulb_sparkle",
    "likert",
    "line",
    "line_dashes",
    "line_flow_diagonal_up_right",
    "line_horizontal_1",
    "line_horizontal_1_dashes",
    "line_horizontal_2_dashes_solid",
    "line_horizontal_3",
    "line_horizontal_4",
    "line_style",
    "line_style_sketch",
    "line_thickness",
    "link",
    "link_add",
    "link_dismiss",
    "link_edit",
    "link_multiple",
    "link_off",
    "link_person",
    "link_settings",
    "link_square",
    "list",
    "list_bar",
    "live",
    "live_off",
    "local_language",
    "location",
    "location_add",
    "location_arrow",
    "location_checkmark",
    "location_dismiss",
    "location_live",
    "location_off",
    "location_ripple",
    "location_settings",
    "location_target_square",
    "lock_closed",
    "lock_closed_key",
    "lock_closed_ribbon",
    "lock_multiple",
    "lock_open",
    "lock_shield",
    "lottery",
    "luggage",
    "mail",
    "mail_add",
    "mail_alert",
    "mail_all_read",
    "mail_arrow_clockwise",
    "mail_arrow_double_back",
    "mail_arrow_up",
    "mail_attach",
    "mail_checkmark",
    "mail_clock",
    "mail_copy",
    "mail_data_bar",
    "mail_dismiss",
    "mail_edit",
    "mail_error",
    "mail_fish_hook",
    "mail_inbox",
    "mail_inbox_add",
    "mail_inbox_all",
    "mail_inbox_arrow_right",
    "mail_inbox_arrow_up",
    "mail_inbox_checkmark",
    "mail_inbox_dismiss",
    "mail_link",
    "mail_list",
    "mail_multiple",
    "mail_off",
    "mail_open_person",
    "mail_prohibited",
    "mail_read",
    "mail_read_briefcase",
    "mail_read_multiple",
    "mail_rewind",
    "mail_template",
    "mail_unread",
    "mail_warning",
    "map",
    "map_drive",
    "markdown",
    "match_app_layout",
    "math_format_linear",
    "math_format_professional",
    "math_formula",
    "math_symbols",
    "maximize",
    "medal",
    "meet_now",
    "megaphone",
    "megaphone_circle",
    "megaphone_loud",
    "megaphone_off",
    "mention",
    "merge",
    "mic",
    "mic_link",
    "mic_off",
    "mic_prohibited",
    "mic_pulse",
    "mic_pulse_off",
    "mic_record",
    "mic_settings",
    "mic_sparkle",
    "mic_sync",
    "microphone_chat",
    "microscope",
    "midi",
    "midi_off",
    "mobile_optimized",
    "mold",
    "molecule",
    "money",
    "money_calculator",
    "money_dismiss",
    "money_hand",
    "money_off",
    "money_settings",
    "more_circle",
    "more_horizontal",
    "more_vertical",
    "mountain_location_bottom",
    "mountain_location_top",
    "mountain_trail",
    "movies_and_tv",
    "multiplier_1_2x",
    "multiplier_1_5x",
    "multiplier_1_8x",
    "multiplier_1x",
    "multiplier_2x",
    "multiplier_5x",
    "multiselect_ltr",
    "multiselect_rtl",
    "music_note_1",
    "music_note_2",
    "music_note_off_1",
    "music_note_off_2",
    "my_location",
    "navigation",
    "navigation_briefcase",
    "navigation_person",
    "navigation_unread",
    "network_check",
    "new",
    "news",
    "next",
    "next_frame",
    "note",
    "note_add",
    "note_edit",
    "notebook",
    "notebook_add",
    "notebook_error",
    "notebook_lightning",
    "notebook_question_mark",
    "notebook_section",
    "notebook_section_arrow_right",
    "notebook_subsection",
    "notebook_sync",
    "notepad",
    "notepad_person",
    "notepad_person_off",
    "notepad_sparkle",
    "number_circle_0",
    "number_circle_1",
    "number_circle_2",
    "number_circle_3",
    "number_circle_4",
    "number_circle_5",
    "number_circle_6",
    "number_circle_7",
    "number_circle_8",
    "number_circle_9",
    "number_row",
    "number_symbol",
    "number_symbol_dismiss",
    "number_symbol_square",
    "omega",
    "open",
    "open_folder",
    "open_off",
    "options",
    "options_speaker",
    "organization",
    "organization_add",
    "organization_horizontal",
    "orientation",
    "orientation_portrait",
    "oval",
    "oven",
    "padding_down",
    "padding_left",
    "padding_right",
    "padding_top",
    "page_fit",
    "paint_brush",
    "paint_brush_arrow_down",
    "paint_brush_arrow_up",
    "paint_brush_sparkle",
    "paint_brush_subtract",
    "paint_bucket",
    "paint_bucket_brush",
    "pair",
    "panel_left",
    "panel_left_add",
    "panel_left_contract",
    "panel_left_expand",
    "panel_left_focus_right",
    "panel_left_header",
    "panel_left_header_add",
    "panel_left_header_key",
    "panel_left_key",
    "panel_left_text",
    "panel_left_text_add",
    "panel_left_text_dismiss",
    "panel_right",
    "panel_right_contract",
    "panel_right_cursor",
    "panel_right_gallery",
    "panel_top_gallery",
    "password",
    "password_clock",
    "patch",
    "patient",
    "pause",
    "pause_circle",
    "payment",
    "payment_wireless",
    "pen",
    "pen_dismiss",
    "pen_off",
    "pen_prohibited",
    "pen_sparkle",
    "pen_sync",
    "people",
    "people_add",
    "people_audience",
    "people_call",
    "people_chat",
    "people_checkmark",
    "people_communication",
    "people_community",
    "people_community_add",
    "people_edit",
    "people_error",
    "people_interwoven",
    "people_link",
    "people_list",
    "people_lock",
    "people_money",
    "people_prohibited",
    "people_queue",
    "people_search",
    "people_settings",
    "people_star",
    "people_subtract",
    "people_swap",
    "people_sync",
    "people_team",
    "people_team_add",
    "people_team_delete",
    "people_team_toolbox",
    "person",
    "person_accounts",
    "person_add",
    "person_alert",
    "person_alert_off",
    "person_arrow_back",
    "person_arrow_left",
    "person_arrow_right",
    "person_available",
    "person_board",
    "person_board_add",
    "person_briefcase",
    "person_call",
    "person_chat",
    "person_circle",
    "person_circle_off",
    "person_clock",
    "person_delete",
    "person_edit",
    "person_error",
    "person_feedback",
    "person_guest",
    "person_head_hint",
    "person_heart",
    "person_home",
    "person_info",
    "person_key",
    "person_lightbulb",
    "person_link",
    "person_lock",
    "person_mail",
    "person_money",
    "person_note",
    "person_passkey",
    "person_phone",
    "person_pill",
    "person_prohibited",
    "person_question_mark",
    "person_ribbon",
    "person_search",
    "person_shield",
    "person_sound_spatial",
    "person_square",
    "person_square_add",
    "person_square_checkmark",
    "person_star",
    "person_starburst",
    "person_subtract",
    "person_support",
    "person_swap",
    "person_sync",
    "person_tag",
    "person_tentative",
    "person_voice",
    "person_walking",
    "person_warning",
    "phone",
    "phone_add",
    "phone_arrow_right",
    "phone_briefcase",
    "phone_chat",
    "phone_checkmark",
    "phone_desktop",
    "phone_dismiss",
    "phone_edit",
    "phone_footer_arrow_down",
    "phone_header_arrow_up",
    "phone_key",
    "phone_laptop",
    "phone_link_setup",
    "phone_lock",
    "phone_multiple",
    "phone_multiple_settings",
    "phone_page_header",
    "phone_pagination",
    "phone_person",
    "phone_screen_time",
    "phone_shake",
    "phone_span_in",
    "phone_span_out",
    "phone_speaker",
    "phone_status_bar",
    "phone_subtract",
    "phone_tablet",
    "phone_update",
    "phone_update_checkmark",
    "phone_vertical_scroll",
    "phone_vibrate",
    "photo_filter",
    "pi",
    "picture_in_picture",
    "picture_in_picture_enter",
    "picture_in_picture_exit",
    "pill",
    "pin",
    "pin_off",
    "pipeline",
    "pivot",
    "planet",
    "plant_cattail",
    "plant_grass",
    "plant_ragweed",
    "play",
    "play_circle",
    "play_circle_hint",
    "play_circle_hint_half",
    "play_circle_sparkle",
    "plug_connected",
    "plug_connected_settings",
    "plug_disconnected",
    "plug_puzzle",
    "point_scan",
    "poll",
    "poll_horizontal",
    "poll_off",
    "port_hdmi",
    "port_micro_usb",
    "port_usb_a",
    "port_usb_c",
    "position_backward",
    "position_forward",
    "position_to_back",
    "position_to_front",
    "power",
    "predictions",
    "premium",
    "premium_person",
    "presence_available",
    "presence_away",
    "presence_blocked",
    "presence_busy",
    "presence_dnd",
    "presence_offline",
    "presence_oof",
    "presence_tentative",
    "presence_unknown",
    "presenter",
    "presenter_off",
    "preview_link",
    "previous",
    "previous_frame",
    "print",
    "print_add",
    "production",
    "production_checkmark",
    "prohibited",
    "prohibited_multiple",
    "projection_screen",
    "projection_screen_dismiss",
    "projection_screen_text",
    "prompt",
    "protocol_handler",
    "pulse",
    "pulse_square",
    "puzzle_cube",
    "puzzle_cube_piece",
    "puzzle_piece",
    "qr_code",
    "question",
    "question_circle",
    "quiz",
    "quiz_new",
    "radio_button",
    "rating_mature",
    "ratio_one_to_one",
    "re_order",
    "re_order_dots_horizontal",
    "re_order_dots_vertical",
    "re_order_vertical",
    "read_aloud",
    "reading_list",
    "reading_list_add",
    "reading_mode_mobile",
    "real_estate",
    "receipt",
    "receipt_add",
    "receipt_bag",
    "receipt_cube",
    "receipt_money",
    "receipt_play",
    "receipt_sparkles",
    "record",
    "record_stop",
    "rectangle_landscape",
    "rectangle_landscape_hint_copy",
    "rectangle_landscape_sparkle",
    "rectangle_landscape_sync",
    "rectangle_landscape_sync_off",
    "rectangle_portrait",
    "remix_add",
    "rename",
    "rename_a",
    "replay",
    "resize",
    "resize_image",
    "resize_large",
    "resize_small",
    "resize_table",
    "resize_video",
    "reward",
    "rewind",
    "rhombus",
    "ribbon",
    "ribbon_add",
    "ribbon_off",
    "ribbon_star",
    "road",
    "road_cone",
    "rocket",
    "rotate_left",
    "rotate_right",
    "router",
    "router_off",
    "row_child",
    "row_triple",
    "rss",
    "ruler",
    "run",
    "sanitize",
    "save",
    "save_arrow_right",
    "save_copy",
    "save_edit",
    "save_multiple",
    "save_sync",
    "savings",
    "scale_fill",
    "scale_fit",
    "scales",
    "scan",
    "scan_camera",
    "scan_dash",
    "scan_object",
    "scan_person",
    "scan_qr_code",
    "scan_table",
    "scan_text",
    "scan_thumb_up",
    "scan_thumb_up_off",
    "scan_type",
    "scan_type_checkmark",
    "scan_type_off",
    "scratchpad",
    "screen_search",
    "screenshot",
    "screenshot_record",
    "script",
    "search",
    "search_info",
    "search_sparkle",
    "search_square",
    "search_visual",
    "seat",
    "seat_add",
    "select_all_off",
    "select_all_on",
    "select_object",
    "select_object_skew",
    "select_object_skew_dismiss",
    "select_object_skew_edit",
    "send",
    "send_beaker",
    "send_clock",
    "send_copy",
    "send_person",
    "serial_port",
    "serial_port_off",
    "server",
    "server_link",
    "service_bell",
    "settings",
    "settings_chat",
    "settings_cog_multiple",
    "shape_exclude",
    "shape_intersect",
    "shape_organic",
    "shape_subtract",
    "shape_union",
    "shapes",
    "share",
    "share_android",
    "share_close_tray",
    "share_ios",
    "share_multiple",
    "share_screen_person",
    "share_screen_person_overlay",
    "share_screen_person_overlay_inside",
    "share_screen_person_p",
    "share_screen_start",
    "share_screen_stop",
    "shield",
    "shield_add",
    "shield_arrow_right",
    "shield_badge",
    "shield_checkmark",
    "shield_dismiss",
    "shield_error",
    "shield_globe",
    "shield_keyhole",
    "shield_lock",
    "shield_prohibited",
    "shield_question",
    "shield_settings",
    "shield_task",
    "shifts",
    "shifts_30_minutes",
    "shifts_activity",
    "shifts_add",
    "shifts_availability",
    "shifts_checkmark",
    "shifts_day",
    "shifts_open",
    "shifts_prohibited",
    "shifts_question_mark",
    "shifts_team",
    "shopping_bag",
    "shopping_bag_add",
    "shopping_bag_arrow_left",
    "shopping_bag_checkmark",
    "shopping_bag_dismiss",
    "shopping_bag_pause",
    "shopping_bag_percent",
    "shopping_bag_play",
    "shopping_bag_tag",
    "shortpick",
    "showerhead",
    "sign_out",
    "signature",
    "sim",
    "sine_wave_dots",
    "skip_back_10",
    "skip_back_15",
    "skip_forward_10",
    "skip_forward_15",
    "skip_forward_30",
    "skip_forward_tab",
    "slash_forward",
    "sleep",
    "slide_add",
    "slide_arrow_forward",
    "slide_arrow_right",
    "slide_content",
    "slide_eraser",
    "slide_grid",
    "slide_hide",
    "slide_layout",
    "slide_link",
    "slide_microphone",
    "slide_multiple",
    "slide_multiple_arrow_right",
    "slide_multiple_search",
    "slide_play",
    "slide_record",
    "slide_search",
    "slide_settings",
    "slide_size",
    "slide_text",
    "slide_text_call",
    "slide_text_cursor",
    "slide_text_edit",
    "slide_text_multiple",
    "slide_text_person",
    "slide_text_sparkle",
    "slide_text_title",
    "slide_text_title_add",
    "slide_text_title_checkmark",
    "slide_text_title_edit",
    "slide_transition",
    "smartwatch",
    "smartwatch_dot",
    "snooze",
    "sound_source",
    "sound_wave_circle",
    "sound_wave_circle_add",
    "sound_wave_circle_sparkle",
    "sound_wave_circle_sparkle_off",
    "sound_wave_circle_subtract",
    "space_3d",
    "spacebar",
    "sparkle",
    "sparkle_action",
    "sparkle_circle",
    "sparkle_circle_off",
    "sparkle_info",
    "sparkle_off",
    "spatula_spoon",
    "speaker_0",
    "speaker_1",
    "speaker_2",
    "speaker_bluetooth",
    "speaker_box",
    "speaker_edit",
    "speaker_mute",
    "speaker_off",
    "speaker_settings",
    "speaker_usb",
    "split_horizontal",
    "split_vertical",
    "sport",
    "sport_american_football",
    "sport_baseball",
    "sport_basketball",
    "sport_cricket_ball",
    "sport_cricket_bat",
    "sport_hockey",
    "sport_soccer",
    "square",
    "square_arrow_forward",
    "square_dovetail_joint",
    "square_hint",
    "square_hint_apps",
    "square_hint_hexagon",
    "square_hint_sparkles",
    "square_multiple",
    "square_shadow",
    "square_text_arrow_repeat_all",
    "stack",
    "stack_add",
    "stack_arrow_forward",
    "stack_off",
    "stack_star",
    "stack_vertical",
    "star",
    "star_add",
    "star_arrow_back",
    "star_arrow_right_end",
    "star_arrow_right_start",
    "star_checkmark",
    "star_dismiss",
    "star_edit",
    "star_emphasis",
    "star_half",
    "star_line_horizontal_3",
    "star_off",
    "star_one_quarter",
    "star_prohibited",
    "star_settings",
    "star_three_quarter",
    "status",
    "step",
    "steps",
    "stethoscope",
    "sticker",
    "sticker_add",
    "stop",
    "storage",
    "store_microsoft",
    "stream",
    "street_sign",
    "style_guide",
    "sub_grid",
    "subtitles",
    "subtract",
    "subtract_circle",
    "subtract_parentheses",
    "subtract_square",
    "surface_earbuds",
    "surface_hub",
    "swimming_pool",
    "swipe_down",
    "swipe_right",
    "swipe_up",
    "symbols",
    "syringe",
    "system",
    "tab",
    "tab_add",
    "tab_arrow_left",
    "tab_desktop",
    "tab_desktop_arrow_clockwise",
    "tab_desktop_bottom",
    "tab_desktop_image",
    "tab_desktop_link",
    "tab_desktop_multiple",
    "tab_desktop_multiple_bottom",
    "tab_desktop_multiple_sparkle",
    "tab_desktop_search",
    "tab_group",
    "tab_in_private",
    "tab_inprivate_account",
    "tab_prohibited",
    "tab_shield_dismiss",
    "table",
    "table_add",
    "table_alt_text",
    "table_arrow_repeat_all",
    "table_arrow_up",
    "table_bottom_row",
    "table_cell_add",
    "table_cell_center",
    "table_cell_center_arrow_repeat_all",
    "table_cell_center_edit",
    "table_cell_center_link",
    "table_cell_center_search",
    "table_cell_cross",
    "table_cell_cross_brush",
    "table_cell_edit",
    "table_cells_merge",
    "table_cells_split",
    "table_column_top_bottom",
    "table_column_top_bottom_arrow_repeat_all",
    "table_column_top_bottom_edit",
    "table_column_top_bottom_link",
    "table_column_top_bottom_search",
    "table_cursor",
    "table_delete_column",
    "table_delete_row",
    "table_dismiss",
    "table_edit",
    "table_freeze_column",
    "table_freeze_column_and_row",
    "table_freeze_column_and_row_dismiss",
    "table_freeze_column_dismiss",
    "table_freeze_row",
    "table_freeze_row_dismiss",
    "table_insert_column",
    "table_insert_row",
    "table_lightning",
    "table_link",
    "table_lock",
    "table_move_above",
    "table_move_below",
    "table_move_left",
    "table_move_right",
    "table_multiple",
    "table_offset",
    "table_offset_add",
    "table_offset_less_than_or_equal_to",
    "table_offset_settings",
    "table_resize_column",
    "table_resize_row",
    "table_search",
    "table_select_range",
    "table_settings",
    "table_simple",
    "table_simple_checkmark",
    "table_simple_exclude",
    "table_simple_include",
    "table_simple_multiple",
    "table_sparkle",
    "table_stack_above",
    "table_stack_below",
    "table_stack_left",
    "table_stack_right",
    "table_switch",
    "tablet",
    "tablet_laptop",
    "tablet_speaker",
    "tabs",
    "tag",
    "tag_add",
    "tag_dismiss",
    "tag_edit",
    "tag_error",
    "tag_lock",
    "tag_lock_accent",
    "tag_multiple",
    "tag_off",
    "tag_percent",
    "tag_question_mark",
    "tag_reset",
    "tag_search",
    "tap_double",
    "tap_single",
    "target",
    "target_add",
    "target_arrow",
    "target_dismiss",
    "target_edit",
    "target_sparkle",
    "task_list_add",
    "task_list_ltr",
    "task_list_rtl",
    "task_list_square_add",
    "task_list_square_database",
    "task_list_square_ltr",
    "task_list_square_person",
    "task_list_square_rtl",
    "task_list_square_sparkle",
    "tasks_app",
    "teaching",
    "teardrop_bottom_right",
    "teddy",
    "temperature",
    "temperature_degree_celsius",
    "temperature_degree_fahrenheit",
    "tent",
    "tetris_app",
    "text_add_space_after",
    "text_add_space_before",
    "text_add_t",
    "text_align_center",
    "text_align_center_rotate_270",
    "text_align_center_rotate_90",
    "text_align_distributed",
    "text_align_distributed_evenly",
    "text_align_distributed_vertical",
    "text_align_justify",
    "text_align_justify_low",
    "text_align_justify_low_90",
    "text_align_justify_low_rotate_270",
    "text_align_justify_low_rotate_90",
    "text_align_justify_rotate_270",
    "text_align_justify_rotate_90",
    "text_align_left",
    "text_align_left_rotate_270",
    "text_align_left_rotate_90",
    "text_align_right",
    "text_align_right_rotate_270",
    "text_align_right_rotate_90",
    "text_arrow_down_right_column",
    "text_bold",
    "text_box_settings",
    "text_bullet_list",
    "text_bullet_list_270",
    "text_bullet_list_90",
    "text_bullet_list_add",
    "text_bullet_list_ltr",
    "text_bullet_list_ltr_90",
    "text_bullet_list_ltr_rotate_270",
    "text_bullet_list_rtl",
    "text_bullet_list_square",
    "text_bullet_list_square_clock",
    "text_bullet_list_square_edit",
    "text_bullet_list_square_sparkle",
    "text_bullet_list_square_warning",
    "text_bullet_list_tree",
    "text_case_lowercase",
    "text_case_title",
    "text_case_uppercase",
    "text_change_case",
    "text_clear_formatting",
    "text_collapse",
    "text_color",
    "text_color_accent",
    "text_column_one",
    "text_column_one_narrow",
    "text_column_one_semi_narrow",
    "text_column_one_wide",
    "text_column_one_wide_lightning",
    "text_column_three",
    "text_column_two",
    "text_column_two_left",
    "text_column_two_right",
    "text_column_wide",
    "text_continuous",
    "text_density",
    "text_description",
    "text_description_ltr",
    "text_description_rtl",
    "text_direction_horizontal_left",
    "text_direction_horizontal_ltr",
    "text_direction_horizontal_right",
    "text_direction_horizontal_rtl",
    "text_direction_rotate_270_right",
    "text_direction_rotate_315_right",
    "text_direction_rotate_45_right",
    "text_direction_rotate_90_left",
    "text_direction_rotate_90_ltr",
    "text_direction_rotate_90_right",
    "text_direction_rotate_90_rtl",
    "text_direction_vertical",
    "text_edit_style",
    "text_effects",
    "text_effects_sparkle",
    "text_expand",
    "text_field",
    "text_first_line",
    "text_font",
    "text_font_info",
    "text_font_size",
    "text_font_size_off",
    "text_footnote",
    "text_grammar_arrow_left",
    "text_grammar_arrow_right",
    "text_grammar_checkmark",
    "text_grammar_dismiss",
    "text_grammar_lightning",
    "text_grammar_settings",
    "text_grammar_wand",
    "text_hanging",
    "text_header_1",
    "text_header_1_lines",
    "text_header_1_lines_caret",
    "text_header_2",
    "text_header_2_lines",
    "text_header_2_lines_caret",
    "text_header_3",
    "text_header_3_lines",
    "text_header_3_lines_caret",
    "text_header_4",
    "text_header_4_lines_caret",
    "text_header_5",
    "text_header_6",
    "text_indent_decrease",
    "text_indent_decrease_ltr",
    "text_indent_decrease_ltr_90",
    "text_indent_decrease_ltr_rotate_270",
    "text_indent_decrease_rotate_270",
    "text_indent_decrease_rotate_90",
    "text_indent_decrease_rtl",
    "text_indent_decrease_rtl_90",
    "text_indent_decrease_rtl_rotate_270",
    "text_indent_increase",
    "text_indent_increase_ltr",
    "text_indent_increase_ltr_90",
    "text_indent_increase_ltr_rotate_270",
    "text_indent_increase_rotate_270",
    "text_indent_increase_rotate_90",
    "text_indent_increase_rtl",
    "text_indent_increase_rtl_90",
    "text_indent_increase_rtl_rotate_270",
    "text_italic",
    "text_line_spacing",
    "text_list_abc_lowercase_ltr",
    "text_list_abc_uppercase_ltr",
    "text_list_roman_numeral_lowercase",
    "text_list_roman_numeral_uppercase",
    "text_more",
    "text_number_format",
    "text_number_list_ltr",
    "text_number_list_ltr_90",
    "text_number_list_ltr_rotate_270",
    "text_number_list_rotate_270",
    "text_number_list_rotate_90",
    "text_number_list_rtl",
    "text_number_list_rtl_90",
    "text_number_list_rtl_rotate_270",
    "text_paragraph",
    "text_paragraph_direction",
    "text_paragraph_direction_left",
    "text_paragraph_direction_right",
    "text_percent",
    "text_position_behind",
    "text_position_front",
    "text_position_line",
    "text_position_square",
    "text_position_square_left",
    "text_position_square_right",
    "text_position_through",
    "text_position_tight",
    "text_position_top_bottom",
    "text_proofing_tools",
    "text_quote",
    "text_quote_opening",
    "text_sort_ascending",
    "text_sort_descending",
    "text_strikethrough",
    "text_subscript",
    "text_superscript",
    "text_t",
    "text_underline",
    "text_underline_character_u",
    "text_underline_double",
    "text_word_count",
    "text_wrap",
    "text_wrap_off",
    "textbox",
    "textbox_align_bottom",
    "textbox_align_bottom_center",
    "textbox_align_bottom_left",
    "textbox_align_bottom_right",
    "textbox_align_bottom_rotate_90",
    "textbox_align_center",
    "textbox_align_middle",
    "textbox_align_middle_left",
    "textbox_align_middle_right",
    "textbox_align_middle_rotate_90",
    "textbox_align_top",
    "textbox_align_top_center",
    "textbox_align_top_left",
    "textbox_align_top_right",
    "textbox_align_top_rotate_90",
    "textbox_checkmark",
    "textbox_more",
    "textbox_rotate_90",
    "textbox_settings",
    "thinking",
    "threat_actor",
    "thumb_dislike",
    "thumb_like",
    "thumb_like_dislike",
    "ticket_diagonal",
    "ticket_horizontal",
    "time_and_weather",
    "time_picker",
    "timeline",
    "timer",
    "timer_10",
    "timer_2",
    "timer_3",
    "timer_off",
    "toggle_left",
    "toggle_multiple",
    "toggle_right",
    "toolbox",
    "tooltip_quote",
    "tooltip_quote_off",
    "top_speed",
    "translate",
    "translate_auto",
    "translate_off",
    "transmission",
    "transparency_square",
    "tray_item_add",
    "tray_item_remove",
    "tree_deciduous",
    "triangle",
    "triangle_down",
    "trophy",
    "trophy_lock",
    "trophy_off",
    "tv",
    "tv_usb",
    "umbrella",
    "uninstall_app",
    "usb",
    "usb_off",
    "usb_plug",
    "usb_stick",
    "vault",
    "vehicle_bicycle",
    "vehicle_bus",
    "vehicle_cab",
    "vehicle_cable_car",
    "vehicle_car",
    "vehicle_car_collision",
    "vehicle_car_parking",
    "vehicle_car_profile",
    "vehicle_car_profile_ltr",
    "vehicle_car_profile_ltr_clock",
    "vehicle_car_profile_rtl",
    "vehicle_motorcycle",
    "vehicle_ship",
    "vehicle_subway",
    "vehicle_subway_clock",
    "vehicle_tractor",
    "vehicle_truck",
    "vehicle_truck_bag",
    "vehicle_truck_checkmark",
    "vehicle_truck_cube",
    "vehicle_truck_profile",
    "video",
    "video_360",
    "video_add",
    "video_background_effect",
    "video_background_effect_horizontal",
    "video_bluetooth",
    "video_chat",
    "video_clip",
    "video_clip_multiple",
    "video_clip_off",
    "video_clip_optimize",
    "video_clip_wand",
    "video_link",
    "video_multiple",
    "video_off",
    "video_person",
    "video_person_call",
    "video_person_clock",
    "video_person_off",
    "video_person_pulse",
    "video_person_sparkle",
    "video_person_sparkle_off",
    "video_person_star",
    "video_person_star_off",
    "video_play_pause",
    "video_prohibited",
    "video_security",
    "video_settings",
    "video_short",
    "video_short_multiple",
    "video_switch",
    "video_usb",
    "view_desktop",
    "view_desktop_mobile",
    "vip",
    "virtual_network",
    "voicemail",
    "voicemail_shield",
    "vote",
    "walkie_talkie",
    "wallet",
    "wallet_credit_card",
    "wallpaper",
    "wand",
    "warning",
    "warning_lock_open",
    "washer",
    "water",
    "weather_blowing_snow",
    "weather_cloudy",
    "weather_drizzle",
    "weather_duststorm",
    "weather_fog",
    "weather_hail_day",
    "weather_hail_night",
    "weather_haze",
    "weather_humidity",
    "weather_moon",
    "weather_moon_off",
    "weather_partly_cloudy_day",
    "weather_partly_cloudy_night",
    "weather_rain",
    "weather_rain_showers_day",
    "weather_rain_showers_night",
    "weather_rain_snow",
    "weather_snow",
    "weather_snow_shower_day",
    "weather_snow_shower_night",
    "weather_snowflake",
    "weather_squalls",
    "weather_sunny",
    "weather_sunny_high",
    "weather_sunny_low",
    "weather_thunderstorm",
    "web_asset",
    "wheelchair_access",
    "whiteboard",
    "whiteboard_off",
    "wifi_1",
    "wifi_2",
    "wifi_3",
    "wifi_4",
    "wifi_lock",
    "wifi_off",
    "wifi_warning",
    "window",
    "window_ad",
    "window_apps",
    "window_arrow_up",
    "window_brush",
    "window_database",
    "window_dev_tools",
    "window_fingerprint",
    "window_multiple",
    "window_multiple_off",
    "window_new",
    "window_new_rotate_180",
    "window_shield",
    "window_text",
    "window_wrench",
    "work_iq",
    "wrench",
    "wrench_screwdriver",
    "wrench_settings",
    "xbox_console",
    "xbox_controller",
    "xbox_controller_error",
    "xray",
    "zoom_fit",
    "zoom_in",
    "zoom_out",
];

pub const META: super::IconPackMeta = super::IconPackMeta {
    pack: super::IconPack::Fluent,
    upstream: "https://github.com/microsoft/fluentui-system-icons",
    license_id: "MIT",
    icon_count: 4998,
    styles: &["filled", "regular"],
};

pub const AccessTime: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "access_time", "filled"));
pub const Accessibility: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "accessibility", "filled"));
pub const AccessibilityCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "accessibility_checkmark", "filled"));
pub const AccessibilityError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "accessibility_error", "filled"));
pub const AccessibilityMore: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "accessibility_more", "filled"));
pub const AccessibilityQuestionMark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "accessibility_question_mark", "filled"));
pub const Add: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "add", "filled"));
pub const AddCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "add_circle", "filled"));
pub const AddSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "add_square", "filled"));
pub const AddSquareMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "add_square_multiple", "filled"));
pub const AddStarburst: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "add_starburst", "filled"));
pub const AddSubtractCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "add_subtract_circle", "filled"));
pub const Agents: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "agents", "filled"));
pub const AgentsAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "agents_add", "filled"));
pub const AgentsPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "agents_person", "filled"));
pub const AgentsSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "agents_sync", "filled"));
pub const Airplane: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "airplane", "filled"));
pub const AirplaneLanding: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "airplane_landing", "filled"));
pub const AirplaneTakeOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "airplane_take_off", "filled"));
pub const Album: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "album", "filled"));
pub const AlbumAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "album_add", "filled"));
pub const AlbumSubtract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "album_subtract", "filled"));
pub const Alert: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "alert", "filled"));
pub const AlertBadge: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "alert_badge", "filled"));
pub const AlertOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "alert_off", "filled"));
pub const AlertOn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "alert_on", "filled"));
pub const AlertSnooze: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "alert_snooze", "filled"));
pub const AlertUrgent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "alert_urgent", "filled"));
pub const AlignBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_bottom", "filled"));
pub const AlignCenterHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_center_horizontal", "filled"));
pub const AlignCenterVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_center_vertical", "filled"));
pub const AlignLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_left", "filled"));
pub const AlignRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_right", "filled"));
pub const AlignSpaceEvenlyHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_space_evenly_horizontal", "filled"));
pub const AlignSpaceEvenlyVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_space_evenly_vertical", "filled"));
pub const AlignStraighten: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_straighten", "filled"));
pub const AlignTop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_top", "filled"));
pub const AnimalCat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "animal_cat", "filled"));
pub const AnimalDog: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "animal_dog", "filled"));
pub const AnimalPawPrint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "animal_paw_print", "filled"));
pub const AnimalRabbit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "animal_rabbit", "filled"));
pub const AnimalTurtle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "animal_turtle", "filled"));
pub const AppFolder: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "app_folder", "filled"));
pub const AppGeneric: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "app_generic", "filled"));
pub const AppRecent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "app_recent", "filled"));
pub const AppStore: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "app_store", "filled"));
pub const AppTitle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "app_title", "filled"));
pub const ApprovalsApp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "approvals_app", "filled"));
pub const Apps: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "apps", "filled"));
pub const AppsAddIn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "apps_add_in", "filled"));
pub const AppsAddInOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "apps_add_in_off", "filled"));
pub const AppsList: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "apps_list", "filled"));
pub const AppsListDetail: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "apps_list_detail", "filled"));
pub const Archive: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "archive", "filled"));
pub const ArchiveArrowBack: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "archive_arrow_back", "filled"));
pub const ArchiveClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "archive_clock", "filled"));
pub const ArchiveMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "archive_multiple", "filled"));
pub const ArchiveSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "archive_settings", "filled"));
pub const ArrowAutofitContent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_content", "filled"));
pub const ArrowAutofitDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_down", "filled"));
pub const ArrowAutofitHeight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_height", "filled"));
pub const ArrowAutofitHeightDotted: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_height_dotted", "filled"));
pub const ArrowAutofitHeightIn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_height_in", "filled"));
pub const ArrowAutofitUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_up", "filled"));
pub const ArrowAutofitWidth: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_width", "filled"));
pub const ArrowAutofitWidthDotted: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_width_dotted", "filled"));
pub const ArrowBetweenDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_between_down", "filled"));
pub const ArrowBidirectionalLeftRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_bidirectional_left_right", "filled"));
pub const ArrowBidirectionalUpDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_bidirectional_up_down", "filled"));
pub const ArrowBounce: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_bounce", "filled"));
pub const ArrowCircleDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_down", "filled"));
pub const ArrowCircleDownDouble: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_down_double", "filled"));
pub const ArrowCircleDownRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_down_right", "filled"));
pub const ArrowCircleDownSplit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_down_split", "filled"));
pub const ArrowCircleLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_left", "filled"));
pub const ArrowCircleRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_right", "filled"));
pub const ArrowCircleUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_up", "filled"));
pub const ArrowCircleUpLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_up_left", "filled"));
pub const ArrowCircleUpRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_up_right", "filled"));
pub const ArrowCircleUpSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_up_sparkle", "filled"));
pub const ArrowClockwise: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_clockwise", "filled"));
pub const ArrowClockwiseDashes: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_clockwise_dashes", "filled"));
pub const ArrowClockwiseDashesSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_clockwise_dashes_settings", "filled"));
pub const ArrowCollapseAll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_collapse_all", "filled"));
pub const ArrowCounterclockwise: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_counterclockwise", "filled"));
pub const ArrowCounterclockwiseDashes: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_counterclockwise_dashes", "filled"));
pub const ArrowCounterclockwiseInfo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_counterclockwise_info", "filled"));
pub const ArrowCurveDownLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_curve_down_left", "filled"));
pub const ArrowDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_down", "filled"));
pub const ArrowDownExclamation: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_down_exclamation", "filled"));
pub const ArrowDownLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_down_left", "filled"));
pub const ArrowDownRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_down_right", "filled"));
pub const ArrowDownload: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_download", "filled"));
pub const ArrowDownloadOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_download_off", "filled"));
pub const ArrowEnterLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_enter_left", "filled"));
pub const ArrowEnterUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_enter_up", "filled"));
pub const ArrowExit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_exit", "filled"));
pub const ArrowExpand: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_expand", "filled"));
pub const ArrowExpandAll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_expand_all", "filled"));
pub const ArrowExport: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_export", "filled"));
pub const ArrowExportLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_export_ltr", "filled"));
pub const ArrowExportRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_export_rtl", "filled"));
pub const ArrowExportUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_export_up", "filled"));
pub const ArrowFit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_fit", "filled"));
pub const ArrowFitIn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_fit_in", "filled"));
pub const ArrowFlowDiagonalUpRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_flow_diagonal_up_right", "filled"));
pub const ArrowFlowSquareMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_flow_square_multiple", "filled"));
pub const ArrowFlowUpRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_flow_up_right", "filled"));
pub const ArrowFlowUpRightRectangleMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_flow_up_right_rectangle_multiple", "filled"));
pub const ArrowForward: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_forward", "filled"));
pub const ArrowForwardDownLightning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_forward_down_lightning", "filled"));
pub const ArrowForwardDownPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_forward_down_person", "filled"));
pub const ArrowHookDownLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_hook_down_left", "filled"));
pub const ArrowHookDownRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_hook_down_right", "filled"));
pub const ArrowHookUpLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_hook_up_left", "filled"));
pub const ArrowHookUpRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_hook_up_right", "filled"));
pub const ArrowImport: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_import", "filled"));
pub const ArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_left", "filled"));
pub const ArrowMaximize: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_maximize", "filled"));
pub const ArrowMaximizeTopLeftBottomRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_maximize_top_left_bottom_right", "filled"));
pub const ArrowMaximizeVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_maximize_vertical", "filled"));
pub const ArrowMinimize: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_minimize", "filled"));
pub const ArrowMinimizeTopLeftBottomRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_minimize_top_left_bottom_right", "filled"));
pub const ArrowMinimizeVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_minimize_vertical", "filled"));
pub const ArrowMove: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_move", "filled"));
pub const ArrowNext: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_next", "filled"));
pub const ArrowOutlineDownLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_outline_down_left", "filled"));
pub const ArrowOutlineUpRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_outline_up_right", "filled"));
pub const ArrowParagraph: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_paragraph", "filled"));
pub const ArrowPrevious: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_previous", "filled"));
pub const ArrowRedo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_redo", "filled"));
pub const ArrowRepeat1: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_repeat_1", "filled"));
pub const ArrowRepeatAll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_repeat_all", "filled"));
pub const ArrowRepeatAllOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_repeat_all_off", "filled"));
pub const ArrowReply: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_reply", "filled"));
pub const ArrowReplyAll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_reply_all", "filled"));
pub const ArrowReplyDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_reply_down", "filled"));
pub const ArrowReset: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_reset", "filled"));
pub const ArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_right", "filled"));
pub const ArrowRotateClockwise: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_rotate_clockwise", "filled"));
pub const ArrowRotateCounterclockwise: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_rotate_counterclockwise", "filled"));
pub const ArrowRouting: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_routing", "filled"));
pub const ArrowRoutingRectangleMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_routing_rectangle_multiple", "filled"));
pub const ArrowShuffle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_shuffle", "filled"));
pub const ArrowShuffleOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_shuffle_off", "filled"));
pub const ArrowSort: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sort", "filled"));
pub const ArrowSortDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sort_down", "filled"));
pub const ArrowSortDownLines: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sort_down_lines", "filled"));
pub const ArrowSortUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sort_up", "filled"));
pub const ArrowSortUpLines: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sort_up_lines", "filled"));
pub const ArrowSplit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_split", "filled"));
pub const ArrowSquareDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_square_down", "filled"));
pub const ArrowSquareUpRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_square_up_right", "filled"));
pub const ArrowStepIn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_step_in", "filled"));
pub const ArrowStepInDiagonalDownLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_step_in_diagonal_down_left", "filled"));
pub const ArrowStepInLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_step_in_left", "filled"));
pub const ArrowStepInRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_step_in_right", "filled"));
pub const ArrowStepOut: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_step_out", "filled"));
pub const ArrowSwap: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_swap", "filled"));
pub const ArrowSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sync", "filled"));
pub const ArrowSyncCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sync_checkmark", "filled"));
pub const ArrowSyncCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sync_circle", "filled"));
pub const ArrowSyncDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sync_dismiss", "filled"));
pub const ArrowTrending: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending", "filled"));
pub const ArrowTrendingCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_checkmark", "filled"));
pub const ArrowTrendingDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_down", "filled"));
pub const ArrowTrendingLines: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_lines", "filled"));
pub const ArrowTrendingSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_settings", "filled"));
pub const ArrowTrendingSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_sparkle", "filled"));
pub const ArrowTrendingText: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_text", "filled"));
pub const ArrowTrendingWrench: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_wrench", "filled"));
pub const ArrowTurnBidirectionalDownRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_turn_bidirectional_down_right", "filled"));
pub const ArrowTurnRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_turn_right", "filled"));
pub const ArrowUndo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_undo", "filled"));
pub const ArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_up", "filled"));
pub const ArrowUpExclamation: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_up_exclamation", "filled"));
pub const ArrowUpLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_up_left", "filled"));
pub const ArrowUpRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_up_right", "filled"));
pub const ArrowUpRightDashes: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_up_right_dashes", "filled"));
pub const ArrowUpSquareSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_up_square_settings", "filled"));
pub const ArrowUpload: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_upload", "filled"));
pub const ArrowsBidirectional: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrows_bidirectional", "filled"));
pub const Attach: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "attach", "filled"));
pub const AttachArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "attach_arrow_right", "filled"));
pub const AttachText: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "attach_text", "filled"));
pub const AutoFitHeight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "auto_fit_height", "filled"));
pub const AutoFitWidth: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "auto_fit_width", "filled"));
pub const Autocorrect: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "autocorrect", "filled"));
pub const Autopilot: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "autopilot", "filled"));
pub const AutopilotFace: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "autopilot_face", "filled"));
pub const Autosum: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "autosum", "filled"));
pub const Backpack: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "backpack", "filled"));
pub const BackpackAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "backpack_add", "filled"));
pub const Backspace: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "backspace", "filled"));
pub const Badge: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "badge", "filled"));
pub const Balloon: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "balloon", "filled"));
pub const BarcodeScanner: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "barcode_scanner", "filled"));
pub const BarcodeScannerAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "barcode_scanner_add", "filled"));
pub const BarcodeScannerDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "barcode_scanner_dismiss", "filled"));
pub const Battery0: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_0", "filled"));
pub const Battery1: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_1", "filled"));
pub const Battery10: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_10", "filled"));
pub const Battery2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_2", "filled"));
pub const Battery3: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_3", "filled"));
pub const Battery4: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_4", "filled"));
pub const Battery5: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_5", "filled"));
pub const Battery6: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_6", "filled"));
pub const Battery7: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_7", "filled"));
pub const Battery8: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_8", "filled"));
pub const Battery9: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_9", "filled"));
pub const BatteryCharge: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_charge", "filled"));
pub const BatteryCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_checkmark", "filled"));
pub const BatterySaver: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_saver", "filled"));
pub const BatteryWarning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_warning", "filled"));
pub const Beach: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "beach", "filled"));
pub const Beaker: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "beaker", "filled"));
pub const BeakerAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "beaker_add", "filled"));
pub const BeakerDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "beaker_dismiss", "filled"));
pub const BeakerEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "beaker_edit", "filled"));
pub const Bed: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bed", "filled"));
pub const Bench: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bench", "filled"));
pub const BinFull: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bin_full", "filled"));
pub const BinRecycle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bin_recycle", "filled"));
pub const BinRecycleFull: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bin_recycle_full", "filled"));
pub const BinderTriangle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "binder_triangle", "filled"));
pub const Bluetooth: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bluetooth", "filled"));
pub const BluetoothConnected: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bluetooth_connected", "filled"));
pub const BluetoothDisabled: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bluetooth_disabled", "filled"));
pub const BluetoothSearching: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bluetooth_searching", "filled"));
pub const Blur: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "blur", "filled"));
pub const Board: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "board", "filled"));
pub const BoardHeart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "board_heart", "filled"));
pub const BoardSplit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "board_split", "filled"));
pub const Book: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book", "filled"));
pub const BookAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_add", "filled"));
pub const BookArrowClockwise: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_arrow_clockwise", "filled"));
pub const BookClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_clock", "filled"));
pub const BookCoins: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_coins", "filled"));
pub const BookCompass: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_compass", "filled"));
pub const BookContacts: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_contacts", "filled"));
pub const BookDatabase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_database", "filled"));
pub const BookExclamationMark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_exclamation_mark", "filled"));
pub const BookGlobe: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_globe", "filled"));
pub const BookInformation: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_information", "filled"));
pub const BookLetter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_letter", "filled"));
pub const BookNumber: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_number", "filled"));
pub const BookOpen: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_open", "filled"));
pub const BookOpenGlobe: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_open_globe", "filled"));
pub const BookOpenLightbulb: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_open_lightbulb", "filled"));
pub const BookOpenMicrophone: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_open_microphone", "filled"));
pub const BookPulse: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_pulse", "filled"));
pub const BookQuestionMark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_question_mark", "filled"));
pub const BookQuestionMarkRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_question_mark_rtl", "filled"));
pub const BookSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_search", "filled"));
pub const BookStar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_star", "filled"));
pub const BookTheta: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_theta", "filled"));
pub const BookToolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_toolbox", "filled"));
pub const Bookmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bookmark", "filled"));
pub const BookmarkAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bookmark_add", "filled"));
pub const BookmarkMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bookmark_multiple", "filled"));
pub const BookmarkOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bookmark_off", "filled"));
pub const BookmarkSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bookmark_search", "filled"));
pub const BorderAll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_all", "filled"));
pub const BorderBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_bottom", "filled"));
pub const BorderBottomDouble: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_bottom_double", "filled"));
pub const BorderBottomThick: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_bottom_thick", "filled"));
pub const BorderInside: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_inside", "filled"));
pub const BorderLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_left", "filled"));
pub const BorderLeftRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_left_right", "filled"));
pub const BorderNone: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_none", "filled"));
pub const BorderOutside: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_outside", "filled"));
pub const BorderOutsideThick: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_outside_thick", "filled"));
pub const BorderRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_right", "filled"));
pub const BorderTop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_top", "filled"));
pub const BorderTopBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_top_bottom", "filled"));
pub const BorderTopBottomDouble: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_top_bottom_double", "filled"));
pub const BorderTopBottomThick: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_top_bottom_thick", "filled"));
pub const Bot: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bot", "filled"));
pub const BotAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bot_add", "filled"));
pub const BotSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bot_sparkle", "filled"));
pub const BowTie: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bow_tie", "filled"));
pub const BowlChopsticks: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bowl_chopsticks", "filled"));
pub const BowlSalad: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bowl_salad", "filled"));
pub const Box: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box", "filled"));
pub const BoxArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_arrow_left", "filled"));
pub const BoxArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_arrow_up", "filled"));
pub const BoxCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_checkmark", "filled"));
pub const BoxDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_dismiss", "filled"));
pub const BoxEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_edit", "filled"));
pub const BoxMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_multiple", "filled"));
pub const BoxMultipleArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_multiple_arrow_left", "filled"));
pub const BoxMultipleArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_multiple_arrow_right", "filled"));
pub const BoxMultipleCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_multiple_checkmark", "filled"));
pub const BoxMultipleSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_multiple_search", "filled"));
pub const BoxSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_search", "filled"));
pub const BoxToolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_toolbox", "filled"));
pub const Braces: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "braces", "filled"));
pub const BracesVariable: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "braces_variable", "filled"));
pub const Brain: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "brain", "filled"));
pub const BrainCircuit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "brain_circuit", "filled"));
pub const BrainSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "brain_sparkle", "filled"));
pub const Branch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "branch", "filled"));
pub const BranchCompare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "branch_compare", "filled"));
pub const BranchFork: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "branch_fork", "filled"));
pub const BranchForkHint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "branch_fork_hint", "filled"));
pub const BranchForkLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "branch_fork_link", "filled"));
pub const BreakoutRoom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "breakout_room", "filled"));
pub const Briefcase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "briefcase", "filled"));
pub const BriefcaseMedical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "briefcase_medical", "filled"));
pub const BriefcaseOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "briefcase_off", "filled"));
pub const BriefcasePerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "briefcase_person", "filled"));
pub const BriefcaseSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "briefcase_search", "filled"));
pub const BrightnessHigh: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "brightness_high", "filled"));
pub const BrightnessLow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "brightness_low", "filled"));
pub const BroadActivityFeed: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "broad_activity_feed", "filled"));
pub const Broom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "broom", "filled"));
pub const Bug: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bug", "filled"));
pub const Building: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building", "filled"));
pub const BuildingBank: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_bank", "filled"));
pub const BuildingBankLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_bank_link", "filled"));
pub const BuildingBankToolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_bank_toolbox", "filled"));
pub const BuildingCloud: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_cloud", "filled"));
pub const BuildingDesktop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_desktop", "filled"));
pub const BuildingFactory: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_factory", "filled"));
pub const BuildingGovernment: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_government", "filled"));
pub const BuildingGovernmentSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_government_search", "filled"));
pub const BuildingHome: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_home", "filled"));
pub const BuildingLighthouse: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_lighthouse", "filled"));
pub const BuildingMosque: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_mosque", "filled"));
pub const BuildingMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_multiple", "filled"));
pub const BuildingPeople: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_people", "filled"));
pub const BuildingRetail: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_retail", "filled"));
pub const BuildingRetailMoney: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_retail_money", "filled"));
pub const BuildingRetailMore: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_retail_more", "filled"));
pub const BuildingRetailShield: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_retail_shield", "filled"));
pub const BuildingRetailToolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_retail_toolbox", "filled"));
pub const BuildingShop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_shop", "filled"));
pub const BuildingSkyscraper: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_skyscraper", "filled"));
pub const BuildingSwap: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_swap", "filled"));
pub const BuildingTownhouse: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_townhouse", "filled"));
pub const Calculator: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calculator", "filled"));
pub const CalculatorArrowClockwise: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calculator_arrow_clockwise", "filled"));
pub const CalculatorMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calculator_multiple", "filled"));
pub const Calendar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar", "filled"));
pub const Calendar3Day: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_3_day", "filled"));
pub const CalendarAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_add", "filled"));
pub const CalendarAgenda: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_agenda", "filled"));
pub const CalendarAgendaClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_agenda_clock", "filled"));
pub const CalendarArrowCounterclockwise: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_arrow_counterclockwise", "filled"));
pub const CalendarArrowDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_arrow_down", "filled"));
pub const CalendarArrowRepeatAll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_arrow_repeat_all", "filled"));
pub const CalendarArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_arrow_right", "filled"));
pub const CalendarAssistant: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_assistant", "filled"));
pub const CalendarCancel: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_cancel", "filled"));
pub const CalendarChat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_chat", "filled"));
pub const CalendarCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_checkmark", "filled"));
pub const CalendarCheckmarkCenter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_checkmark_center", "filled"));
pub const CalendarCheckmarkSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_checkmark_sparkle", "filled"));
pub const CalendarClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_clock", "filled"));
pub const CalendarDataBar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_data_bar", "filled"));
pub const CalendarDate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_date", "filled"));
pub const CalendarDay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_day", "filled"));
pub const CalendarEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_edit", "filled"));
pub const CalendarEmpty: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_empty", "filled"));
pub const CalendarError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_error", "filled"));
pub const CalendarEye: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_eye", "filled"));
pub const CalendarLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_link", "filled"));
pub const CalendarLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_lock", "filled"));
pub const CalendarLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_ltr", "filled"));
pub const CalendarMonth: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_month", "filled"));
pub const CalendarMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_multiple", "filled"));
pub const CalendarNote: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_note", "filled"));
pub const CalendarPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_person", "filled"));
pub const CalendarPlay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_play", "filled"));
pub const CalendarQuestionMark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_question_mark", "filled"));
pub const CalendarRecord: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_record", "filled"));
pub const CalendarReply: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_reply", "filled"));
pub const CalendarRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_rtl", "filled"));
pub const CalendarSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_settings", "filled"));
pub const CalendarShield: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_shield", "filled"));
pub const CalendarSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_sparkle", "filled"));
pub const CalendarStar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_star", "filled"));
pub const CalendarSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_sync", "filled"));
pub const CalendarTemplate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_template", "filled"));
pub const CalendarToday: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_today", "filled"));
pub const CalendarToolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_toolbox", "filled"));
pub const CalendarVideo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_video", "filled"));
pub const CalendarWeekNumbers: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_week_numbers", "filled"));
pub const CalendarWeekStart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_week_start", "filled"));
pub const CalendarWorkWeek: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_work_week", "filled"));
pub const Call: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call", "filled"));
pub const CallAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_add", "filled"));
pub const CallCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_checkmark", "filled"));
pub const CallChevronDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_chevron_down", "filled"));
pub const CallDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_dismiss", "filled"));
pub const CallEnd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_end", "filled"));
pub const CallForward: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_forward", "filled"));
pub const CallInbound: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_inbound", "filled"));
pub const CallMissed: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_missed", "filled"));
pub const CallOutbound: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_outbound", "filled"));
pub const CallPark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_park", "filled"));
pub const CallPause: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_pause", "filled"));
pub const CallProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_prohibited", "filled"));
pub const CallRectangleLandscape: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_rectangle_landscape", "filled"));
pub const CallSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_square", "filled"));
pub const CallTransfer: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_transfer", "filled"));
pub const CallWarning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_warning", "filled"));
pub const CalligraphyPen: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calligraphy_pen", "filled"));
pub const Camera: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera", "filled"));
pub const CameraAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera_add", "filled"));
pub const CameraArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera_arrow_up", "filled"));
pub const CameraDome: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera_dome", "filled"));
pub const CameraOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera_off", "filled"));
pub const CameraSparkles: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera_sparkles", "filled"));
pub const CameraSwitch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera_switch", "filled"));
pub const CardUi: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "card_ui", "filled"));
pub const CardUiInfo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "card_ui_info", "filled"));
pub const CardUiPortraitFlip: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "card_ui_portrait_flip", "filled"));
pub const CaretDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "caret_down", "filled"));
pub const CaretDownRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "caret_down_right", "filled"));
pub const CaretLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "caret_left", "filled"));
pub const CaretRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "caret_right", "filled"));
pub const CaretUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "caret_up", "filled"));
pub const Cart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cart", "filled"));
pub const Cast: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cast", "filled"));
pub const CastMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cast_multiple", "filled"));
pub const CatchUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "catch_up", "filled"));
pub const Cellular3g: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_3g", "filled"));
pub const Cellular4g: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_4g", "filled"));
pub const Cellular5g: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_5g", "filled"));
pub const CellularData1: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_data_1", "filled"));
pub const CellularData2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_data_2", "filled"));
pub const CellularData3: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_data_3", "filled"));
pub const CellularData4: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_data_4", "filled"));
pub const CellularData5: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_data_5", "filled"));
pub const CellularOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_off", "filled"));
pub const CellularWarning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_warning", "filled"));
pub const CenterHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "center_horizontal", "filled"));
pub const CenterVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "center_vertical", "filled"));
pub const Certificate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "certificate", "filled"));
pub const CertificateOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "certificate_off", "filled"));
pub const Channel: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel", "filled"));
pub const ChannelAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_add", "filled"));
pub const ChannelAlert: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_alert", "filled"));
pub const ChannelArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_arrow_left", "filled"));
pub const ChannelArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_arrow_right", "filled"));
pub const ChannelDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_dismiss", "filled"));
pub const ChannelShare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_share", "filled"));
pub const ChannelSubtract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_subtract", "filled"));
pub const ChartMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chart_multiple", "filled"));
pub const ChartPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chart_person", "filled"));
pub const Chat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat", "filled"));
pub const ChatAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_add", "filled"));
pub const ChatArrowBackDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_arrow_back_down", "filled"));
pub const ChatBubblesQuestion: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_bubbles_question", "filled"));
pub const ChatCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_checkmark", "filled"));
pub const ChatCursor: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_cursor", "filled"));
pub const ChatDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_dismiss", "filled"));
pub const ChatEmpty: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_empty", "filled"));
pub const ChatHelp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_help", "filled"));
pub const ChatHintHalf: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_hint_half", "filled"));
pub const ChatHistory: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_history", "filled"));
pub const ChatLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_lock", "filled"));
pub const ChatMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_multiple", "filled"));
pub const ChatMultipleCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_multiple_checkmark", "filled"));
pub const ChatMultipleHeart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_multiple_heart", "filled"));
pub const ChatMultipleMinus: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_multiple_minus", "filled"));
pub const ChatMultiplePerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_multiple_person", "filled"));
pub const ChatOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_off", "filled"));
pub const ChatSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_settings", "filled"));
pub const ChatSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_sparkle", "filled"));
pub const ChatVideo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_video", "filled"));
pub const ChatWarning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_warning", "filled"));
pub const Check: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "check", "filled"));
pub const Checkbox1: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_1", "filled"));
pub const Checkbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_2", "filled"));
pub const CheckboxArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_arrow_right", "filled"));
pub const CheckboxChecked: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_checked", "filled"));
pub const CheckboxIndeterminate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_indeterminate", "filled"));
pub const CheckboxPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_person", "filled"));
pub const CheckboxUnchecked: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_unchecked", "filled"));
pub const CheckboxWarning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_warning", "filled"));
pub const Checkmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark", "filled"));
pub const CheckmarkCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_circle", "filled"));
pub const CheckmarkCircleHint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_circle_hint", "filled"));
pub const CheckmarkCircleSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_circle_sparkle", "filled"));
pub const CheckmarkCircleSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_circle_square", "filled"));
pub const CheckmarkCircleWarning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_circle_warning", "filled"));
pub const CheckmarkLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_lock", "filled"));
pub const CheckmarkSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_square", "filled"));
pub const CheckmarkStarburst: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_starburst", "filled"));
pub const CheckmarkUnderlineCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_underline_circle", "filled"));
pub const Chess: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chess", "filled"));
pub const ChevronCircleDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_circle_down", "filled"));
pub const ChevronCircleLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_circle_left", "filled"));
pub const ChevronCircleRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_circle_right", "filled"));
pub const ChevronCircleUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_circle_up", "filled"));
pub const ChevronDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_down", "filled"));
pub const ChevronDownUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_down_up", "filled"));
pub const ChevronLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_left", "filled"));
pub const ChevronRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_right", "filled"));
pub const ChevronUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_up", "filled"));
pub const ChevronUpDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_up_down", "filled"));
pub const Circle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle", "filled"));
pub const CircleEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_edit", "filled"));
pub const CircleHalfFill: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_half_fill", "filled"));
pub const CircleHighlight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_highlight", "filled"));
pub const CircleHint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_hint", "filled"));
pub const CircleHintCursor: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_hint_cursor", "filled"));
pub const CircleHintDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_hint_dismiss", "filled"));
pub const CircleHintHalfVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_hint_half_vertical", "filled"));
pub const CircleImage: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_image", "filled"));
pub const CircleLine: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_line", "filled"));
pub const CircleMultipleConcentric: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_multiple_concentric", "filled"));
pub const CircleMultipleConcentricDashes: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_multiple_concentric_dashes", "filled"));
pub const CircleMultipleHintCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_multiple_hint_checkmark", "filled"));
pub const CircleOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_off", "filled"));
pub const CircleShadow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_shadow", "filled"));
pub const CircleSmall: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_small", "filled"));
pub const CircleSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_sparkle", "filled"));
pub const City: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "city", "filled"));
pub const Class: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "class", "filled"));
pub const Classification: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "classification", "filled"));
pub const ClearFormatting: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clear_formatting", "filled"));
pub const Clipboard: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard", "filled"));
pub const Clipboard3Day: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_3_day", "filled"));
pub const ClipboardArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_arrow_right", "filled"));
pub const ClipboardBrush: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_brush", "filled"));
pub const ClipboardChatEmpty: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_chat_empty", "filled"));
pub const ClipboardCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_checkmark", "filled"));
pub const ClipboardClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_clock", "filled"));
pub const ClipboardCode: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_code", "filled"));
pub const ClipboardDataBar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_data_bar", "filled"));
pub const ClipboardDay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_day", "filled"));
pub const ClipboardError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_error", "filled"));
pub const ClipboardHeart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_heart", "filled"));
pub const ClipboardImage: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_image", "filled"));
pub const ClipboardLetter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_letter", "filled"));
pub const ClipboardLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_link", "filled"));
pub const ClipboardMarkdown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_markdown", "filled"));
pub const ClipboardMathFormula: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_math_formula", "filled"));
pub const ClipboardMonth: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_month", "filled"));
pub const ClipboardMore: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_more", "filled"));
pub const ClipboardNumber123: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_number_123", "filled"));
pub const ClipboardOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_off", "filled"));
pub const ClipboardPaste: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_paste", "filled"));
pub const ClipboardPulse: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_pulse", "filled"));
pub const ClipboardSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_search", "filled"));
pub const ClipboardSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_settings", "filled"));
pub const ClipboardTask: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_task", "filled"));
pub const ClipboardTaskAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_task_add", "filled"));
pub const ClipboardTaskListLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_task_list_ltr", "filled"));
pub const ClipboardTaskListRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_task_list_rtl", "filled"));
pub const ClipboardTextEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_text_edit", "filled"));
pub const ClipboardTextLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_text_ltr", "filled"));
pub const ClipboardTextRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_text_rtl", "filled"));
pub const Clock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock", "filled"));
pub const ClockAlarm: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_alarm", "filled"));
pub const ClockArrowDownload: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_arrow_download", "filled"));
pub const ClockBill: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_bill", "filled"));
pub const ClockDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_dismiss", "filled"));
pub const ClockLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_lock", "filled"));
pub const ClockPause: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_pause", "filled"));
pub const ClockSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_sparkle", "filled"));
pub const ClockToolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_toolbox", "filled"));
pub const ClockWarning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_warning", "filled"));
pub const ClosedCaption: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "closed_caption", "filled"));
pub const ClosedCaptionOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "closed_caption_off", "filled"));
pub const ClothesHanger: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clothes_hanger", "filled"));
pub const Cloud: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud", "filled"));
pub const CloudAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_add", "filled"));
pub const CloudArchive: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_archive", "filled"));
pub const CloudArrowDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_arrow_down", "filled"));
pub const CloudArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_arrow_right", "filled"));
pub const CloudArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_arrow_up", "filled"));
pub const CloudBeaker: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_beaker", "filled"));
pub const CloudBidirectional: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_bidirectional", "filled"));
pub const CloudCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_checkmark", "filled"));
pub const CloudCube: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_cube", "filled"));
pub const CloudDesktop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_desktop", "filled"));
pub const CloudDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_dismiss", "filled"));
pub const CloudEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_edit", "filled"));
pub const CloudError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_error", "filled"));
pub const CloudFlow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_flow", "filled"));
pub const CloudLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_link", "filled"));
pub const CloudOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_off", "filled"));
pub const CloudSwap: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_swap", "filled"));
pub const CloudSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_sync", "filled"));
pub const CloudWords: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_words", "filled"));
pub const Clover: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clover", "filled"));
pub const Code: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "code", "filled"));
pub const CodeBlock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "code_block", "filled"));
pub const CodeBlockEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "code_block_edit", "filled"));
pub const CodeCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "code_circle", "filled"));
pub const CodeOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "code_off", "filled"));
pub const CoinMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "coin_multiple", "filled"));
pub const CoinStack: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "coin_stack", "filled"));
pub const Collections: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "collections", "filled"));
pub const CollectionsAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "collections_add", "filled"));
pub const CollectionsEmpty: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "collections_empty", "filled"));
pub const Color: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color", "filled"));
pub const ColorBackground: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color_background", "filled"));
pub const ColorFill: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color_fill", "filled"));
pub const ColorLine: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color_line", "filled"));
pub const ColorOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color_off", "filled"));
pub const Column: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "column", "filled"));
pub const ColumnEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "column_edit", "filled"));
pub const ColumnTriple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "column_triple", "filled"));
pub const ColumnTripleEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "column_triple_edit", "filled"));
pub const Comma: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comma", "filled"));
pub const Comment: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment", "filled"));
pub const CommentAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_add", "filled"));
pub const CommentArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_arrow_left", "filled"));
pub const CommentArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_arrow_right", "filled"));
pub const CommentBadge: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_badge", "filled"));
pub const CommentCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_checkmark", "filled"));
pub const CommentDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_dismiss", "filled"));
pub const CommentEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_edit", "filled"));
pub const CommentError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_error", "filled"));
pub const CommentLightning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_lightning", "filled"));
pub const CommentLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_link", "filled"));
pub const CommentMention: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_mention", "filled"));
pub const CommentMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_multiple", "filled"));
pub const CommentMultipleCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_multiple_checkmark", "filled"));
pub const CommentMultipleLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_multiple_link", "filled"));
pub const CommentNote: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_note", "filled"));
pub const CommentOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_off", "filled"));
pub const CommentQuote: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_quote", "filled"));
pub const CommentText: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_text", "filled"));
pub const Communication: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "communication", "filled"));
pub const CommunicationPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "communication_person", "filled"));
pub const CommunicationShield: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "communication_shield", "filled"));
pub const CompassNorthwest: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "compass_northwest", "filled"));
pub const CompassTrueNorth: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "compass_true_north", "filled"));
pub const Component2DoubleTapSwipeDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "component_2_double_tap_swipe_down", "filled"));
pub const Component2DoubleTapSwipeUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "component_2_double_tap_swipe_up", "filled"));
pub const Compose: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "compose", "filled"));
pub const ConferenceRoom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "conference_room", "filled"));
pub const ConferenceRoomSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "conference_room_sparkle", "filled"));
pub const Connected: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "connected", "filled"));
pub const Connector: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "connector", "filled"));
pub const ContactCard: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "contact_card", "filled"));
pub const ContactCardGeneric: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "contact_card_generic", "filled"));
pub const ContactCardGroup: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "contact_card_group", "filled"));
pub const ContactCardRibbon: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "contact_card_ribbon", "filled"));
pub const ContentSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "content_settings", "filled"));
pub const ContentView: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "content_view", "filled"));
pub const ContentViewGallery: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "content_view_gallery", "filled"));
pub const ContentViewGalleryLightning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "content_view_gallery_lightning", "filled"));
pub const ContractDownLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "contract_down_left", "filled"));
pub const ContractUpRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "contract_up_right", "filled"));
pub const ControlButton: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "control_button", "filled"));
pub const ConvertRange: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "convert_range", "filled"));
pub const Cookies: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cookies", "filled"));
pub const Copy: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "copy", "filled"));
pub const CopyAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "copy_add", "filled"));
pub const CopyArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "copy_arrow_right", "filled"));
pub const CopySelect: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "copy_select", "filled"));
pub const Couch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "couch", "filled"));
pub const Counter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "counter", "filled"));
pub const Cowork: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cowork", "filled"));
pub const CreditCardClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "credit_card_clock", "filled"));
pub const CreditCardPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "credit_card_person", "filled"));
pub const CreditCardToolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "credit_card_toolbox", "filled"));
pub const Crop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crop", "filled"));
pub const CropArrowRotate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crop_arrow_rotate", "filled"));
pub const CropInterim: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crop_interim", "filled"));
pub const CropInterimOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crop_interim_off", "filled"));
pub const CropSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crop_sparkle", "filled"));
pub const Crown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crown", "filled"));
pub const CrownSubtract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crown_subtract", "filled"));
pub const Cube: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cube", "filled"));
pub const CubeCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cube_checkmark", "filled"));
pub const CubeMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cube_multiple", "filled"));
pub const CubeQuick: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cube_quick", "filled"));
pub const CubeSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cube_sync", "filled"));
pub const CubeTree: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cube_tree", "filled"));
pub const CurrencyDollarEuro: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "currency_dollar_euro", "filled"));
pub const CurrencyDollarRupee: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "currency_dollar_rupee", "filled"));
pub const Cursor: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cursor", "filled"));
pub const CursorClick: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cursor_click", "filled"));
pub const CursorHover: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cursor_hover", "filled"));
pub const CursorHoverOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cursor_hover_off", "filled"));
pub const Cut: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cut", "filled"));
pub const DarkTheme: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dark_theme", "filled"));
pub const DataArea: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_area", "filled"));
pub const DataBarHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_horizontal", "filled"));
pub const DataBarVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_vertical", "filled"));
pub const DataBarVerticalAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_vertical_add", "filled"));
pub const DataBarVerticalArrowDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_vertical_arrow_down", "filled"));
pub const DataBarVerticalAscending: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_vertical_ascending", "filled"));
pub const DataBarVerticalEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_vertical_edit", "filled"));
pub const DataBarVerticalStar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_vertical_star", "filled"));
pub const DataFunnel: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_funnel", "filled"));
pub const DataHistogram: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_histogram", "filled"));
pub const DataLine: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_line", "filled"));
pub const DataPie: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_pie", "filled"));
pub const DataScatter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_scatter", "filled"));
pub const DataSunburst: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_sunburst", "filled"));
pub const DataTreemap: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_treemap", "filled"));
pub const DataTrending: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_trending", "filled"));
pub const DataUsage: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_usage", "filled"));
pub const DataUsageCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_usage_checkmark", "filled"));
pub const DataUsageEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_usage_edit", "filled"));
pub const DataUsageSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_usage_settings", "filled"));
pub const DataUsageSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_usage_sparkle", "filled"));
pub const DataUsageToolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_usage_toolbox", "filled"));
pub const DataWaterfall: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_waterfall", "filled"));
pub const DataWhisker: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_whisker", "filled"));
pub const Database: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database", "filled"));
pub const DatabaseArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_arrow_right", "filled"));
pub const DatabaseCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_checkmark", "filled"));
pub const DatabaseLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_link", "filled"));
pub const DatabasePerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_person", "filled"));
pub const DatabaseSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_search", "filled"));
pub const DatabaseSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_settings", "filled"));
pub const DatabaseSwitch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_switch", "filled"));
pub const DecimalArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "decimal_arrow_left", "filled"));
pub const DecimalArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "decimal_arrow_right", "filled"));
pub const Delete: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "delete", "filled"));
pub const DeleteDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "delete_dismiss", "filled"));
pub const DeleteOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "delete_off", "filled"));
pub const Dentist: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dentist", "filled"));
pub const DesignIdeas: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "design_ideas", "filled"));
pub const Desk: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desk", "filled"));
pub const DeskCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desk_checkmark", "filled"));
pub const DeskMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desk_multiple", "filled"));
pub const DeskMultipleCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desk_multiple_checkmark", "filled"));
pub const DeskSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desk_sparkle", "filled"));
pub const Desktop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop", "filled"));
pub const DesktopArrowDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_arrow_down", "filled"));
pub const DesktopArrowDownOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_arrow_down_off", "filled"));
pub const DesktopArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_arrow_right", "filled"));
pub const DesktopCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_checkmark", "filled"));
pub const DesktopCursor: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_cursor", "filled"));
pub const DesktopEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_edit", "filled"));
pub const DesktopFlow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_flow", "filled"));
pub const DesktopKeyboard: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_keyboard", "filled"));
pub const DesktopMac: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_mac", "filled"));
pub const DesktopOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_off", "filled"));
pub const DesktopPulse: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_pulse", "filled"));
pub const DesktopSignal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_signal", "filled"));
pub const DesktopSpeaker: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_speaker", "filled"));
pub const DesktopSpeakerOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_speaker_off", "filled"));
pub const DesktopSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_sync", "filled"));
pub const DesktopToolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_toolbox", "filled"));
pub const DesktopTower: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_tower", "filled"));
pub const DeveloperBoard: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "developer_board", "filled"));
pub const DeveloperBoardSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "developer_board_search", "filled"));
pub const DeviceEq: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "device_eq", "filled"));
pub const DeviceMeetingRoom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "device_meeting_room", "filled"));
pub const DeviceMeetingRoomAllInOne: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "device_meeting_room_all_in_one", "filled"));
pub const DeviceMeetingRoomBar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "device_meeting_room_bar", "filled"));
pub const DeviceMeetingRoomRemote: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "device_meeting_room_remote", "filled"));
pub const Diagram: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "diagram", "filled"));
pub const Dialpad: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dialpad", "filled"));
pub const DialpadOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dialpad_off", "filled"));
pub const DialpadQuestionMark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dialpad_question_mark", "filled"));
pub const Diamond: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "diamond", "filled"));
pub const DiamondDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "diamond_dismiss", "filled"));
pub const DiamondLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "diamond_link", "filled"));
pub const Directions: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "directions", "filled"));
pub const Dishwasher: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dishwasher", "filled"));
pub const Dismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dismiss", "filled"));
pub const DismissCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dismiss_circle", "filled"));
pub const DismissSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dismiss_square", "filled"));
pub const Diversity: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "diversity", "filled"));
pub const DividerShort: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "divider_short", "filled"));
pub const DividerTall: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "divider_tall", "filled"));
pub const Dock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dock", "filled"));
pub const DockRow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dock_row", "filled"));
pub const Doctor: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "doctor", "filled"));
pub const Document: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document", "filled"));
pub const Document100: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_100", "filled"));
pub const DocumentAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_add", "filled"));
pub const DocumentArrowDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_arrow_down", "filled"));
pub const DocumentArrowDownOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_arrow_down_off", "filled"));
pub const DocumentArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_arrow_left", "filled"));
pub const DocumentArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_arrow_right", "filled"));
pub const DocumentArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_arrow_up", "filled"));
pub const DocumentBorder: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_border", "filled"));
pub const DocumentBorderPrint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_border_print", "filled"));
pub const DocumentBriefcase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_briefcase", "filled"));
pub const DocumentBulletList: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_bullet_list", "filled"));
pub const DocumentBulletListArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_bullet_list_arrow_left", "filled"));
pub const DocumentBulletListClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_bullet_list_clock", "filled"));
pub const DocumentBulletListCube: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_bullet_list_cube", "filled"));
pub const DocumentBulletListMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_bullet_list_multiple", "filled"));
pub const DocumentBulletListOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_bullet_list_off", "filled"));
pub const DocumentCatchUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_catch_up", "filled"));
pub const DocumentCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_checkmark", "filled"));
pub const DocumentChevronDouble: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_chevron_double", "filled"));
pub const DocumentCopy: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_copy", "filled"));
pub const DocumentCss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_css", "filled"));
pub const DocumentCsv: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_csv", "filled"));
pub const DocumentCube: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_cube", "filled"));
pub const DocumentData: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_data", "filled"));
pub const DocumentDataLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_data_link", "filled"));
pub const DocumentDataLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_data_lock", "filled"));
pub const DocumentDatabase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_database", "filled"));
pub const DocumentDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_dismiss", "filled"));
pub const DocumentEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_edit", "filled"));
pub const DocumentEndnote: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_endnote", "filled"));
pub const DocumentError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_error", "filled"));
pub const DocumentFit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_fit", "filled"));
pub const DocumentFlowchart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_flowchart", "filled"));
pub const DocumentFolder: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_folder", "filled"));
pub const DocumentFooter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_footer", "filled"));
pub const DocumentFooterDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_footer_dismiss", "filled"));
pub const DocumentGlobe: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_globe", "filled"));
pub const DocumentHeader: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_header", "filled"));
pub const DocumentHeaderArrowDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_header_arrow_down", "filled"));
pub const DocumentHeaderDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_header_dismiss", "filled"));
pub const DocumentHeaderFooter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_header_footer", "filled"));
pub const DocumentHeart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_heart", "filled"));
pub const DocumentHeartPulse: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_heart_pulse", "filled"));
pub const DocumentJavascript: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_javascript", "filled"));
pub const DocumentLandscape: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_landscape", "filled"));
pub const DocumentLandscapeData: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_landscape_data", "filled"));
pub const DocumentLandscapeSplit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_landscape_split", "filled"));
pub const DocumentLandscapeSplitHint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_landscape_split_hint", "filled"));
pub const DocumentLightning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_lightning", "filled"));
pub const DocumentLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_link", "filled"));
pub const DocumentLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_lock", "filled"));
pub const DocumentMargins: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_margins", "filled"));
pub const DocumentMention: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_mention", "filled"));
pub const DocumentMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_multiple", "filled"));
pub const DocumentMultiplePercent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_multiple_percent", "filled"));
pub const DocumentMultipleProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_multiple_prohibited", "filled"));
pub const DocumentOnePage: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page", "filled"));
pub const DocumentOnePageAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page_add", "filled"));
pub const DocumentOnePageColumns: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page_columns", "filled"));
pub const DocumentOnePageLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page_link", "filled"));
pub const DocumentOnePageMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page_multiple", "filled"));
pub const DocumentOnePageMultipleSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page_multiple_sparkle", "filled"));
pub const DocumentOnePageSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page_sparkle", "filled"));
pub const DocumentPageBottomCenter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_bottom_center", "filled"));
pub const DocumentPageBottomLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_bottom_left", "filled"));
pub const DocumentPageBottomRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_bottom_right", "filled"));
pub const DocumentPageBreak: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_break", "filled"));
pub const DocumentPageNumber: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_number", "filled"));
pub const DocumentPageTopCenter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_top_center", "filled"));
pub const DocumentPageTopLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_top_left", "filled"));
pub const DocumentPageTopRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_top_right", "filled"));
pub const DocumentPdf: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_pdf", "filled"));
pub const DocumentPercent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_percent", "filled"));
pub const DocumentPill: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_pill", "filled"));
pub const DocumentPrint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_print", "filled"));
pub const DocumentProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_prohibited", "filled"));
pub const DocumentQuestionMark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_question_mark", "filled"));
pub const DocumentQueue: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_queue", "filled"));
pub const DocumentQueueAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_queue_add", "filled"));
pub const DocumentQueueMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_queue_multiple", "filled"));
pub const DocumentRibbon: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_ribbon", "filled"));
pub const DocumentSave: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_save", "filled"));
pub const DocumentSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_search", "filled"));
pub const DocumentSignature: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_signature", "filled"));
pub const DocumentSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_sparkle", "filled"));
pub const DocumentSplitHint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_split_hint", "filled"));
pub const DocumentSplitHintOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_split_hint_off", "filled"));
pub const DocumentSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_square", "filled"));
pub const DocumentSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_sync", "filled"));
pub const DocumentTable: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_table", "filled"));
pub const DocumentTableArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_table_arrow_right", "filled"));
pub const DocumentTableCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_table_checkmark", "filled"));
pub const DocumentTableCube: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_table_cube", "filled"));
pub const DocumentTableSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_table_search", "filled"));
pub const DocumentTableTruck: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_table_truck", "filled"));
pub const DocumentTarget: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_target", "filled"));
pub const DocumentText: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_text", "filled"));
pub const DocumentTextClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_text_clock", "filled"));
pub const DocumentTextExtract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_text_extract", "filled"));
pub const DocumentTextLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_text_link", "filled"));
pub const DocumentTextToolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_text_toolbox", "filled"));
pub const DocumentToolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_toolbox", "filled"));
pub const DocumentWidth: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_width", "filled"));
pub const DocumentWord: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_word", "filled"));
pub const Door: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "door", "filled"));
pub const DoorAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "door_add", "filled"));
pub const DoorArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "door_arrow_left", "filled"));
pub const DoorTag: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "door_tag", "filled"));
pub const DoubleSwipeDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "double_swipe_down", "filled"));
pub const DoubleSwipeUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "double_swipe_up", "filled"));
pub const DoubleTapSwipeDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "double_tap_swipe_down", "filled"));
pub const DoubleTapSwipeUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "double_tap_swipe_up", "filled"));
pub const Drafts: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drafts", "filled"));
pub const Drag: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drag", "filled"));
pub const DrawImage: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "draw_image", "filled"));
pub const DrawShape: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "draw_shape", "filled"));
pub const DrawText: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "draw_text", "filled"));
pub const Drawer: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drawer", "filled"));
pub const DrawerAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drawer_add", "filled"));
pub const DrawerArrowDownload: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drawer_arrow_download", "filled"));
pub const DrawerDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drawer_dismiss", "filled"));
pub const DrawerPlay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drawer_play", "filled"));
pub const DrawerSubtract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drawer_subtract", "filled"));
pub const DrinkBeer: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drink_beer", "filled"));
pub const DrinkCoffee: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drink_coffee", "filled"));
pub const DrinkMargarita: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drink_margarita", "filled"));
pub const DrinkToGo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drink_to_go", "filled"));
pub const DrinkWine: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drink_wine", "filled"));
pub const DriveTrain: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drive_train", "filled"));
pub const Drop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drop", "filled"));
pub const DualScreen: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen", "filled"));
pub const DualScreenAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_add", "filled"));
pub const DualScreenArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_arrow_right", "filled"));
pub const DualScreenArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_arrow_up", "filled"));
pub const DualScreenClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_clock", "filled"));
pub const DualScreenClosedAlert: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_closed_alert", "filled"));
pub const DualScreenDesktop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_desktop", "filled"));
pub const DualScreenDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_dismiss", "filled"));
pub const DualScreenGroup: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_group", "filled"));
pub const DualScreenHeader: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_header", "filled"));
pub const DualScreenLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_lock", "filled"));
pub const DualScreenMirror: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_mirror", "filled"));
pub const DualScreenPagination: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_pagination", "filled"));
pub const DualScreenSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_settings", "filled"));
pub const DualScreenSpan: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_span", "filled"));
pub const DualScreenSpeaker: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_speaker", "filled"));
pub const DualScreenStatusBar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_status_bar", "filled"));
pub const DualScreenTablet: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_tablet", "filled"));
pub const DualScreenUpdate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_update", "filled"));
pub const DualScreenVerticalScroll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_vertical_scroll", "filled"));
pub const DualScreenVibrate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_vibrate", "filled"));
pub const Dumbbell: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dumbbell", "filled"));
pub const Dust: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dust", "filled"));
pub const Earth: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "earth", "filled"));
pub const EarthLeaf: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "earth_leaf", "filled"));
pub const Edit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit", "filled"));
pub const EditArrowBack: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_arrow_back", "filled"));
pub const EditLineHorizontal3: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_line_horizontal_3", "filled"));
pub const EditLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_lock", "filled"));
pub const EditOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_off", "filled"));
pub const EditPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_person", "filled"));
pub const EditProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_prohibited", "filled"));
pub const EditSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_settings", "filled"));
pub const Elevator: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "elevator", "filled"));
pub const Emoji: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji", "filled"));
pub const EmojiAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_add", "filled"));
pub const EmojiAngry: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_angry", "filled"));
pub const EmojiEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_edit", "filled"));
pub const EmojiHand: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_hand", "filled"));
pub const EmojiHint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_hint", "filled"));
pub const EmojiLaugh: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_laugh", "filled"));
pub const EmojiMeh: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_meh", "filled"));
pub const EmojiMeme: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_meme", "filled"));
pub const EmojiMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_multiple", "filled"));
pub const EmojiSad: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_sad", "filled"));
pub const EmojiSadSlight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_sad_slight", "filled"));
pub const EmojiSmileSlight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_smile_slight", "filled"));
pub const EmojiSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_sparkle", "filled"));
pub const EmojiSurprise: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_surprise", "filled"));
pub const Engine: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "engine", "filled"));
pub const EqualCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "equal_circle", "filled"));
pub const EqualOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "equal_off", "filled"));
pub const Eraser: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eraser", "filled"));
pub const EraserMedium: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eraser_medium", "filled"));
pub const EraserSegment: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eraser_segment", "filled"));
pub const EraserSmall: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eraser_small", "filled"));
pub const EraserTool: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eraser_tool", "filled"));
pub const ErrorCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "error_circle", "filled"));
pub const ErrorCircleHint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "error_circle_hint", "filled"));
pub const ExpandUpLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "expand_up_left", "filled"));
pub const ExpandUpRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "expand_up_right", "filled"));
pub const ExtendedDock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "extended_dock", "filled"));
pub const Eye: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eye", "filled"));
pub const EyeCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eye_circle", "filled"));
pub const EyeLines: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eye_lines", "filled"));
pub const EyeOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eye_off", "filled"));
pub const EyeTracking: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eye_tracking", "filled"));
pub const EyeTrackingOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eye_tracking_off", "filled"));
pub const Eyedropper: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eyedropper", "filled"));
pub const EyedropperOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eyedropper_off", "filled"));
pub const FStop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "f_stop", "filled"));
pub const FastAcceleration: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fast_acceleration", "filled"));
pub const FastForward: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fast_forward", "filled"));
pub const Feed: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "feed", "filled"));
pub const Filmstrip: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filmstrip", "filled"));
pub const FilmstripArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filmstrip_arrow_up", "filled"));
pub const FilmstripGlobe: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filmstrip_globe", "filled"));
pub const FilmstripImage: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filmstrip_image", "filled"));
pub const FilmstripPlay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filmstrip_play", "filled"));
pub const FilmstripSplit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filmstrip_split", "filled"));
pub const Filter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filter", "filled"));
pub const FilterAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filter_add", "filled"));
pub const FilterDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filter_dismiss", "filled"));
pub const FilterSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filter_sync", "filled"));
pub const Fingerprint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fingerprint", "filled"));
pub const Fire: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fire", "filled"));
pub const Fireplace: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fireplace", "filled"));
pub const FixedWidth: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fixed_width", "filled"));
pub const Flag: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flag", "filled"));
pub const FlagClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flag_clock", "filled"));
pub const FlagOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flag_off", "filled"));
pub const FlagPride: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flag_pride", "filled"));
pub const FlagPrideIntersexInclusiveProgress: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flag_pride_intersex_inclusive_progress", "filled"));
pub const FlagPridePhiladelphia: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flag_pride_philadelphia", "filled"));
pub const FlagPrideProgress: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flag_pride_progress", "filled"));
pub const Flash: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash", "filled"));
pub const FlashAuto: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash_auto", "filled"));
pub const FlashCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash_checkmark", "filled"));
pub const FlashFlow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash_flow", "filled"));
pub const FlashOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash_off", "filled"));
pub const FlashSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash_settings", "filled"));
pub const FlashSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash_sparkle", "filled"));
pub const Flashlight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flashlight", "filled"));
pub const FlashlightOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flashlight_off", "filled"));
pub const FlipHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flip_horizontal", "filled"));
pub const FlipVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flip_vertical", "filled"));
pub const Flow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flow", "filled"));
pub const FlowArrow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flow_arrow", "filled"));
pub const FlowDot: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flow_dot", "filled"));
pub const FlowSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flow_sparkle", "filled"));
pub const Flowchart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flowchart", "filled"));
pub const FlowchartCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flowchart_circle", "filled"));
pub const Fluent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fluent", "filled"));
pub const Fluid: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fluid", "filled"));
pub const Folder: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder", "filled"));
pub const FolderAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_add", "filled"));
pub const FolderArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_arrow_left", "filled"));
pub const FolderArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_arrow_right", "filled"));
pub const FolderArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_arrow_up", "filled"));
pub const FolderDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_dismiss", "filled"));
pub const FolderDocument: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_document", "filled"));
pub const FolderGlobe: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_globe", "filled"));
pub const FolderLightning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_lightning", "filled"));
pub const FolderLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_link", "filled"));
pub const FolderMail: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_mail", "filled"));
pub const FolderMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_multiple", "filled"));
pub const FolderOpen: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_open", "filled"));
pub const FolderOpenDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_open_down", "filled"));
pub const FolderOpenVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_open_vertical", "filled"));
pub const FolderPeople: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_people", "filled"));
pub const FolderPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_person", "filled"));
pub const FolderProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_prohibited", "filled"));
pub const FolderSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_search", "filled"));
pub const FolderSwap: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_swap", "filled"));
pub const FolderSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_sync", "filled"));
pub const FolderZip: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_zip", "filled"));
pub const FontDecrease: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "font_decrease", "filled"));
pub const FontIncrease: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "font_increase", "filled"));
pub const FontSpaceTrackingIn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "font_space_tracking_in", "filled"));
pub const FontSpaceTrackingOut: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "font_space_tracking_out", "filled"));
pub const Food: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food", "filled"));
pub const FoodApple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_apple", "filled"));
pub const FoodCake: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_cake", "filled"));
pub const FoodCarrot: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_carrot", "filled"));
pub const FoodChickenLeg: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_chicken_leg", "filled"));
pub const FoodEgg: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_egg", "filled"));
pub const FoodFish: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_fish", "filled"));
pub const FoodGrains: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_grains", "filled"));
pub const FoodPizza: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_pizza", "filled"));
pub const FoodToast: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_toast", "filled"));
pub const Form: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "form", "filled"));
pub const FormMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "form_multiple", "filled"));
pub const FormMultipleCollection: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "form_multiple_collection", "filled"));
pub const FormNew: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "form_new", "filled"));
pub const Fps120: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fps_120", "filled"));
pub const Fps240: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fps_240", "filled"));
pub const Fps30: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fps_30", "filled"));
pub const Fps60: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fps_60", "filled"));
pub const Fps960: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fps_960", "filled"));
pub const Frame: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "frame", "filled"));
pub const FullScreenMaximize: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "full_screen_maximize", "filled"));
pub const FullScreenMinimize: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "full_screen_minimize", "filled"));
pub const Games: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "games", "filled"));
pub const GanttChart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gantt_chart", "filled"));
pub const Gas: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gas", "filled"));
pub const GasPump: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gas_pump", "filled"));
pub const Gauge: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gauge", "filled"));
pub const GaugeRotate0: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gauge_rotate_0", "filled"));
pub const GaugeRotate315: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gauge_rotate_315", "filled"));
pub const Gavel: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gavel", "filled"));
pub const Gesture: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gesture", "filled"));
pub const Gif: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gif", "filled"));
pub const Gift: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift", "filled"));
pub const GiftCard: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift_card", "filled"));
pub const GiftCardAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift_card_add", "filled"));
pub const GiftCardArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift_card_arrow_right", "filled"));
pub const GiftCardMoney: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift_card_money", "filled"));
pub const GiftCardMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift_card_multiple", "filled"));
pub const GiftOpen: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift_open", "filled"));
pub const Glance: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "glance", "filled"));
pub const GlanceHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "glance_horizontal", "filled"));
pub const GlanceHorizontalSparkles: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "glance_horizontal_sparkles", "filled"));
pub const Glasses: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "glasses", "filled"));
pub const GlassesOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "glasses_off", "filled"));
pub const Globe: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe", "filled"));
pub const GlobeAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_add", "filled"));
pub const GlobeArrowForward: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_arrow_forward", "filled"));
pub const GlobeArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_arrow_up", "filled"));
pub const GlobeClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_clock", "filled"));
pub const GlobeDesktop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_desktop", "filled"));
pub const GlobeError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_error", "filled"));
pub const GlobeLocation: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_location", "filled"));
pub const GlobeOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_off", "filled"));
pub const GlobePerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_person", "filled"));
pub const GlobeProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_prohibited", "filled"));
pub const GlobeSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_search", "filled"));
pub const GlobeShield: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_shield", "filled"));
pub const GlobeSurface: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_surface", "filled"));
pub const GlobeSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_sync", "filled"));
pub const GlobeVideo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_video", "filled"));
pub const GlobeWarning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_warning", "filled"));
pub const Grid: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "grid", "filled"));
pub const GridCircles: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "grid_circles", "filled"));
pub const GridDots: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "grid_dots", "filled"));
pub const Group: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "group", "filled"));
pub const GroupDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "group_dismiss", "filled"));
pub const GroupList: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "group_list", "filled"));
pub const GroupReturn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "group_return", "filled"));
pub const Guardian: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "guardian", "filled"));
pub const Guest: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "guest", "filled"));
pub const GuestAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "guest_add", "filled"));
pub const Guitar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "guitar", "filled"));
pub const HandDraw: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_draw", "filled"));
pub const HandLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_left", "filled"));
pub const HandLeftChat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_left_chat", "filled"));
pub const HandMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_multiple", "filled"));
pub const HandMultipleStack: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_multiple_stack", "filled"));
pub const HandPoint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_point", "filled"));
pub const HandRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_right", "filled"));
pub const HandRightOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_right_off", "filled"));
pub const HandWave: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_wave", "filled"));
pub const Handshake: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "handshake", "filled"));
pub const HapticStrong: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "haptic_strong", "filled"));
pub const HapticWeak: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "haptic_weak", "filled"));
pub const HardDrive: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hard_drive", "filled"));
pub const HardDriveCall: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hard_drive_call", "filled"));
pub const HatGraduation: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hat_graduation", "filled"));
pub const HatGraduationAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hat_graduation_add", "filled"));
pub const HatGraduationSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hat_graduation_sparkle", "filled"));
pub const Hd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hd", "filled"));
pub const HdOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hd_off", "filled"));
pub const Hdr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hdr", "filled"));
pub const HdrOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hdr_off", "filled"));
pub const Headphones: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "headphones", "filled"));
pub const HeadphonesSoundWave: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "headphones_sound_wave", "filled"));
pub const Headset: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "headset", "filled"));
pub const HeadsetAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "headset_add", "filled"));
pub const HeadsetVr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "headset_vr", "filled"));
pub const HeadsetVrOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "headset_vr_off", "filled"));
pub const Heart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "heart", "filled"));
pub const HeartBroken: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "heart_broken", "filled"));
pub const HeartCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "heart_circle", "filled"));
pub const HeartCircleHint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "heart_circle_hint", "filled"));
pub const HeartOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "heart_off", "filled"));
pub const HeartPulse: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "heart_pulse", "filled"));
pub const Hexagon: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hexagon", "filled"));
pub const HexagonSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hexagon_sparkle", "filled"));
pub const HexagonThree: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hexagon_three", "filled"));
pub const Highlight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "highlight", "filled"));
pub const HighlightAccent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "highlight_accent", "filled"));
pub const Highway: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "highway", "filled"));
pub const History: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "history", "filled"));
pub const HistoryDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "history_dismiss", "filled"));
pub const Home: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home", "filled"));
pub const HomeAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_add", "filled"));
pub const HomeCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_checkmark", "filled"));
pub const HomeDatabase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_database", "filled"));
pub const HomeEmpty: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_empty", "filled"));
pub const HomeGarage: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_garage", "filled"));
pub const HomeHeart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_heart", "filled"));
pub const HomeMoney: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_money", "filled"));
pub const HomeMore: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_more", "filled"));
pub const HomePerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_person", "filled"));
pub const HomeSplit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_split", "filled"));
pub const Hourglass: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hourglass", "filled"));
pub const HourglassHalf: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hourglass_half", "filled"));
pub const HourglassOneQuarter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hourglass_one_quarter", "filled"));
pub const HourglassThreeQuarter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hourglass_three_quarter", "filled"));
pub const Icons: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "icons", "filled"));
pub const Image: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image", "filled"));
pub const ImageAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_add", "filled"));
pub const ImageAltText: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_alt_text", "filled"));
pub const ImageArrowBack: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_arrow_back", "filled"));
pub const ImageArrowCounterclockwise: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_arrow_counterclockwise", "filled"));
pub const ImageArrowForward: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_arrow_forward", "filled"));
pub const ImageBorder: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_border", "filled"));
pub const ImageCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_circle", "filled"));
pub const ImageCopy: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_copy", "filled"));
pub const ImageEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_edit", "filled"));
pub const ImageGlobe: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_globe", "filled"));
pub const ImageMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_multiple", "filled"));
pub const ImageOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_off", "filled"));
pub const ImageProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_prohibited", "filled"));
pub const ImageReflection: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_reflection", "filled"));
pub const ImageSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_search", "filled"));
pub const ImageShadow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_shadow", "filled"));
pub const ImageSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_sparkle", "filled"));
pub const ImageSplit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_split", "filled"));
pub const ImageTable: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_table", "filled"));
pub const ImmersiveReader: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "immersive_reader", "filled"));
pub const Important: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "important", "filled"));
pub const Incognito: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "incognito", "filled"));
pub const Info: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "info", "filled"));
pub const InfoSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "info_sparkle", "filled"));
pub const InkStroke: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ink_stroke", "filled"));
pub const InkStrokeArrowDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ink_stroke_arrow_down", "filled"));
pub const InkStrokeArrowUpDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ink_stroke_arrow_up_down", "filled"));
pub const InkingTool: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "inking_tool", "filled"));
pub const InkingToolAccent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "inking_tool_accent", "filled"));
pub const InprivateAccount: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "inprivate_account", "filled"));
pub const IosArrow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ios_arrow", "filled"));
pub const IosArrowLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ios_arrow_ltr", "filled"));
pub const IosArrowRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ios_arrow_rtl", "filled"));
pub const Iot: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "iot", "filled"));
pub const IotAlert: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "iot_alert", "filled"));
pub const ItemCompare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "item_compare", "filled"));
pub const Javascript: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "javascript", "filled"));
pub const Key: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "key", "filled"));
pub const KeyCommand: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "key_command", "filled"));
pub const KeyMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "key_multiple", "filled"));
pub const KeyReset: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "key_reset", "filled"));
pub const Keyboard: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard", "filled"));
pub const Keyboard123: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_123", "filled"));
pub const KeyboardDock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_dock", "filled"));
pub const KeyboardLayoutFloat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_layout_float", "filled"));
pub const KeyboardLayoutOneHandedLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_layout_one_handed_left", "filled"));
pub const KeyboardLayoutResize: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_layout_resize", "filled"));
pub const KeyboardLayoutSplit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_layout_split", "filled"));
pub const KeyboardOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_off", "filled"));
pub const KeyboardShift: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_shift", "filled"));
pub const KeyboardShiftUppercase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_shift_uppercase", "filled"));
pub const KeyboardTab: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_tab", "filled"));
pub const Kiosk: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "kiosk", "filled"));
pub const Laptop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "laptop", "filled"));
pub const LaptopBriefcase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "laptop_briefcase", "filled"));
pub const LaptopMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "laptop_multiple", "filled"));
pub const LaptopOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "laptop_off", "filled"));
pub const LaptopPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "laptop_person", "filled"));
pub const LaptopSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "laptop_settings", "filled"));
pub const Lasso: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lasso", "filled"));
pub const LauncherSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "launcher_settings", "filled"));
pub const Layer: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layer", "filled"));
pub const LayerDiagonal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layer_diagonal", "filled"));
pub const LayerDiagonalAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layer_diagonal_add", "filled"));
pub const LayerDiagonalPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layer_diagonal_person", "filled"));
pub const LayerDiagonalSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layer_diagonal_sparkle", "filled"));
pub const LayoutAddAbove: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_add_above", "filled"));
pub const LayoutAddBelow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_add_below", "filled"));
pub const LayoutCellFour: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_cell_four", "filled"));
pub const LayoutCellFourFocusBottomLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_cell_four_focus_bottom_left", "filled"));
pub const LayoutCellFourFocusBottomRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_cell_four_focus_bottom_right", "filled"));
pub const LayoutCellFourFocusTopLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_cell_four_focus_top_left", "filled"));
pub const LayoutCellFourFocusTopRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_cell_four_focus_top_right", "filled"));
pub const LayoutColumnFour: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_four", "filled"));
pub const LayoutColumnFourFocusCenterLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_four_focus_center_left", "filled"));
pub const LayoutColumnFourFocusCenterRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_four_focus_center_right", "filled"));
pub const LayoutColumnFourFocusLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_four_focus_left", "filled"));
pub const LayoutColumnFourFocusRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_four_focus_right", "filled"));
pub const LayoutColumnOneThirdLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_one_third_left", "filled"));
pub const LayoutColumnOneThirdRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_one_third_right", "filled"));
pub const LayoutColumnOneThirdRightHint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_one_third_right_hint", "filled"));
pub const LayoutColumnThree: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_three", "filled"));
pub const LayoutColumnThreeFocusCenter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_three_focus_center", "filled"));
pub const LayoutColumnThreeFocusLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_three_focus_left", "filled"));
pub const LayoutColumnThreeFocusRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_three_focus_right", "filled"));
pub const LayoutColumnTwo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two", "filled"));
pub const LayoutColumnTwoEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_edit", "filled"));
pub const LayoutColumnTwoFocusLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_focus_left", "filled"));
pub const LayoutColumnTwoFocusRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_focus_right", "filled"));
pub const LayoutColumnTwoSplitLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_split_left", "filled"));
pub const LayoutColumnTwoSplitLeftFocusBottomLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_split_left_focus_bottom_left", "filled"));
pub const LayoutColumnTwoSplitLeftFocusRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_split_left_focus_right", "filled"));
pub const LayoutColumnTwoSplitLeftFocusTopLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_split_left_focus_top_left", "filled"));
pub const LayoutColumnTwoSplitRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_split_right", "filled"));
pub const LayoutColumnTwoSplitRightFocusBottomRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_split_right_focus_bottom_right", "filled"));
pub const LayoutColumnTwoSplitRightFocusLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_split_right_focus_left", "filled"));
pub const LayoutColumnTwoSplitRightFocusTopRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_split_right_focus_top_right", "filled"));
pub const LayoutDynamic: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_dynamic", "filled"));
pub const LayoutInfographic: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_infographic", "filled"));
pub const LayoutRowFour: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_four", "filled"));
pub const LayoutRowFourFocusBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_four_focus_bottom", "filled"));
pub const LayoutRowFourFocusCenterBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_four_focus_center_bottom", "filled"));
pub const LayoutRowFourFocusCenterTop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_four_focus_center_top", "filled"));
pub const LayoutRowFourFocusTop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_four_focus_top", "filled"));
pub const LayoutRowThree: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_three", "filled"));
pub const LayoutRowThreeFocusBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_three_focus_bottom", "filled"));
pub const LayoutRowThreeFocusCenter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_three_focus_center", "filled"));
pub const LayoutRowThreeFocusTop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_three_focus_top", "filled"));
pub const LayoutRowTwo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two", "filled"));
pub const LayoutRowTwoFocusBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_focus_bottom", "filled"));
pub const LayoutRowTwoFocusTop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_focus_top", "filled"));
pub const LayoutRowTwoSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_settings", "filled"));
pub const LayoutRowTwoSplitBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_split_bottom", "filled"));
pub const LayoutRowTwoSplitBottomFocusBottomLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_split_bottom_focus_bottom_left", "filled"));
pub const LayoutRowTwoSplitBottomFocusBottomRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_split_bottom_focus_bottom_right", "filled"));
pub const LayoutRowTwoSplitBottomFocusTop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_split_bottom_focus_top", "filled"));
pub const LayoutRowTwoSplitTop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_split_top", "filled"));
pub const LayoutRowTwoSplitTopFocusBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_split_top_focus_bottom", "filled"));
pub const LayoutRowTwoSplitTopFocusTopLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_split_top_focus_top_left", "filled"));
pub const LayoutRowTwoSplitTopFocusTopRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_split_top_focus_top_right", "filled"));
pub const LeafOne: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "leaf_one", "filled"));
pub const LeafThree: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "leaf_three", "filled"));
pub const LeafTwo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "leaf_two", "filled"));
pub const LearningApp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "learning_app", "filled"));
pub const Library: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "library", "filled"));
pub const Lightbulb: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb", "filled"));
pub const LightbulbCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb_checkmark", "filled"));
pub const LightbulbCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb_circle", "filled"));
pub const LightbulbFilament: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb_filament", "filled"));
pub const LightbulbPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb_person", "filled"));
pub const LightbulbPulse: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb_pulse", "filled"));
pub const LightbulbSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb_sparkle", "filled"));
pub const Likert: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "likert", "filled"));
pub const Line: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line", "filled"));
pub const LineDashes: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_dashes", "filled"));
pub const LineFlowDiagonalUpRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_flow_diagonal_up_right", "filled"));
pub const LineHorizontal1: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_horizontal_1", "filled"));
pub const LineHorizontal1Dashes: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_horizontal_1_dashes", "filled"));
pub const LineHorizontal2DashesSolid: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_horizontal_2_dashes_solid", "filled"));
pub const LineHorizontal3: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_horizontal_3", "filled"));
pub const LineHorizontal4: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_horizontal_4", "filled"));
pub const LineStyle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_style", "filled"));
pub const LineStyleSketch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_style_sketch", "filled"));
pub const LineThickness: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_thickness", "filled"));
pub const Link: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link", "filled"));
pub const LinkAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_add", "filled"));
pub const LinkDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_dismiss", "filled"));
pub const LinkEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_edit", "filled"));
pub const LinkMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_multiple", "filled"));
pub const LinkOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_off", "filled"));
pub const LinkPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_person", "filled"));
pub const LinkSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_settings", "filled"));
pub const LinkSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_square", "filled"));
pub const List: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "list", "filled"));
pub const ListBar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "list_bar", "filled"));
pub const Live: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "live", "filled"));
pub const LiveOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "live_off", "filled"));
pub const LocalLanguage: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "local_language", "filled"));
pub const Location: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location", "filled"));
pub const LocationAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_add", "filled"));
pub const LocationArrow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_arrow", "filled"));
pub const LocationCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_checkmark", "filled"));
pub const LocationDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_dismiss", "filled"));
pub const LocationLive: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_live", "filled"));
pub const LocationOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_off", "filled"));
pub const LocationRipple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_ripple", "filled"));
pub const LocationSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_settings", "filled"));
pub const LocationTargetSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_target_square", "filled"));
pub const LockClosed: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lock_closed", "filled"));
pub const LockClosedKey: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lock_closed_key", "filled"));
pub const LockClosedRibbon: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lock_closed_ribbon", "filled"));
pub const LockMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lock_multiple", "filled"));
pub const LockOpen: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lock_open", "filled"));
pub const LockShield: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lock_shield", "filled"));
pub const Lottery: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lottery", "filled"));
pub const Luggage: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "luggage", "filled"));
pub const Mail: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail", "filled"));
pub const MailAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_add", "filled"));
pub const MailAlert: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_alert", "filled"));
pub const MailAllRead: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_all_read", "filled"));
pub const MailArrowClockwise: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_arrow_clockwise", "filled"));
pub const MailArrowDoubleBack: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_arrow_double_back", "filled"));
pub const MailArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_arrow_up", "filled"));
pub const MailAttach: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_attach", "filled"));
pub const MailCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_checkmark", "filled"));
pub const MailClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_clock", "filled"));
pub const MailCopy: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_copy", "filled"));
pub const MailDataBar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_data_bar", "filled"));
pub const MailDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_dismiss", "filled"));
pub const MailEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_edit", "filled"));
pub const MailError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_error", "filled"));
pub const MailFishHook: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_fish_hook", "filled"));
pub const MailInbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox", "filled"));
pub const MailInboxAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox_add", "filled"));
pub const MailInboxAll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox_all", "filled"));
pub const MailInboxArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox_arrow_right", "filled"));
pub const MailInboxArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox_arrow_up", "filled"));
pub const MailInboxCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox_checkmark", "filled"));
pub const MailInboxDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox_dismiss", "filled"));
pub const MailLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_link", "filled"));
pub const MailList: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_list", "filled"));
pub const MailMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_multiple", "filled"));
pub const MailOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_off", "filled"));
pub const MailOpenPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_open_person", "filled"));
pub const MailProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_prohibited", "filled"));
pub const MailRead: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_read", "filled"));
pub const MailReadBriefcase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_read_briefcase", "filled"));
pub const MailReadMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_read_multiple", "filled"));
pub const MailRewind: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_rewind", "filled"));
pub const MailTemplate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_template", "filled"));
pub const MailUnread: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_unread", "filled"));
pub const MailWarning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_warning", "filled"));
pub const Map: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "map", "filled"));
pub const MapDrive: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "map_drive", "filled"));
pub const Markdown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "markdown", "filled"));
pub const MatchAppLayout: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "match_app_layout", "filled"));
pub const MathFormatLinear: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "math_format_linear", "filled"));
pub const MathFormatProfessional: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "math_format_professional", "filled"));
pub const MathFormula: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "math_formula", "filled"));
pub const MathSymbols: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "math_symbols", "filled"));
pub const Maximize: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "maximize", "filled"));
pub const Medal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "medal", "filled"));
pub const MeetNow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "meet_now", "filled"));
pub const Megaphone: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "megaphone", "filled"));
pub const MegaphoneCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "megaphone_circle", "filled"));
pub const MegaphoneLoud: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "megaphone_loud", "filled"));
pub const MegaphoneOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "megaphone_off", "filled"));
pub const Mention: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mention", "filled"));
pub const Merge: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "merge", "filled"));
pub const Mic: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic", "filled"));
pub const MicLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_link", "filled"));
pub const MicOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_off", "filled"));
pub const MicProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_prohibited", "filled"));
pub const MicPulse: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_pulse", "filled"));
pub const MicPulseOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_pulse_off", "filled"));
pub const MicRecord: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_record", "filled"));
pub const MicSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_settings", "filled"));
pub const MicSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_sparkle", "filled"));
pub const MicSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_sync", "filled"));
pub const MicrophoneChat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "microphone_chat", "filled"));
pub const Microscope: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "microscope", "filled"));
pub const Midi: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "midi", "filled"));
pub const MidiOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "midi_off", "filled"));
pub const MobileOptimized: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mobile_optimized", "filled"));
pub const Mold: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mold", "filled"));
pub const Molecule: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "molecule", "filled"));
pub const Money: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "money", "filled"));
pub const MoneyCalculator: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "money_calculator", "filled"));
pub const MoneyDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "money_dismiss", "filled"));
pub const MoneyHand: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "money_hand", "filled"));
pub const MoneyOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "money_off", "filled"));
pub const MoneySettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "money_settings", "filled"));
pub const MoreCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "more_circle", "filled"));
pub const MoreHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "more_horizontal", "filled"));
pub const MoreVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "more_vertical", "filled"));
pub const MountainLocationBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mountain_location_bottom", "filled"));
pub const MountainLocationTop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mountain_location_top", "filled"));
pub const MountainTrail: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mountain_trail", "filled"));
pub const MoviesAndTv: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "movies_and_tv", "filled"));
pub const Multiplier12x: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiplier_1_2x", "filled"));
pub const Multiplier15x: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiplier_1_5x", "filled"));
pub const Multiplier18x: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiplier_1_8x", "filled"));
pub const Multiplier1x: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiplier_1x", "filled"));
pub const Multiplier2x: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiplier_2x", "filled"));
pub const Multiplier5x: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiplier_5x", "filled"));
pub const MultiselectLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiselect_ltr", "filled"));
pub const MultiselectRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiselect_rtl", "filled"));
pub const MusicNote1: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "music_note_1", "filled"));
pub const MusicNote2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "music_note_2", "filled"));
pub const MusicNoteOff1: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "music_note_off_1", "filled"));
pub const MusicNoteOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "music_note_off_2", "filled"));
pub const MyLocation: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "my_location", "filled"));
pub const Navigation: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "navigation", "filled"));
pub const NavigationBriefcase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "navigation_briefcase", "filled"));
pub const NavigationPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "navigation_person", "filled"));
pub const NavigationUnread: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "navigation_unread", "filled"));
pub const NetworkCheck: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "network_check", "filled"));
pub const New: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "new", "filled"));
pub const News: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "news", "filled"));
pub const Next: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "next", "filled"));
pub const NextFrame: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "next_frame", "filled"));
pub const Note: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "note", "filled"));
pub const NoteAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "note_add", "filled"));
pub const NoteEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "note_edit", "filled"));
pub const Notebook: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook", "filled"));
pub const NotebookAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_add", "filled"));
pub const NotebookError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_error", "filled"));
pub const NotebookLightning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_lightning", "filled"));
pub const NotebookQuestionMark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_question_mark", "filled"));
pub const NotebookSection: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_section", "filled"));
pub const NotebookSectionArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_section_arrow_right", "filled"));
pub const NotebookSubsection: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_subsection", "filled"));
pub const NotebookSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_sync", "filled"));
pub const Notepad: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notepad", "filled"));
pub const NotepadPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notepad_person", "filled"));
pub const NotepadPersonOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notepad_person_off", "filled"));
pub const NotepadSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notepad_sparkle", "filled"));
pub const NumberCircle0: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_0", "filled"));
pub const NumberCircle1: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_1", "filled"));
pub const NumberCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_2", "filled"));
pub const NumberCircle3: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_3", "filled"));
pub const NumberCircle4: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_4", "filled"));
pub const NumberCircle5: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_5", "filled"));
pub const NumberCircle6: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_6", "filled"));
pub const NumberCircle7: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_7", "filled"));
pub const NumberCircle8: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_8", "filled"));
pub const NumberCircle9: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_9", "filled"));
pub const NumberRow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_row", "filled"));
pub const NumberSymbol: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_symbol", "filled"));
pub const NumberSymbolDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_symbol_dismiss", "filled"));
pub const NumberSymbolSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_symbol_square", "filled"));
pub const Omega: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "omega", "filled"));
pub const Open: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "open", "filled"));
pub const OpenFolder: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "open_folder", "filled"));
pub const OpenOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "open_off", "filled"));
pub const Options: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "options", "filled"));
pub const OptionsSpeaker: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "options_speaker", "filled"));
pub const Organization: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "organization", "filled"));
pub const OrganizationAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "organization_add", "filled"));
pub const OrganizationHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "organization_horizontal", "filled"));
pub const Orientation: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "orientation", "filled"));
pub const OrientationPortrait: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "orientation_portrait", "filled"));
pub const Oval: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "oval", "filled"));
pub const Oven: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "oven", "filled"));
pub const PaddingDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "padding_down", "filled"));
pub const PaddingLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "padding_left", "filled"));
pub const PaddingRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "padding_right", "filled"));
pub const PaddingTop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "padding_top", "filled"));
pub const PageFit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "page_fit", "filled"));
pub const PaintBrush: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_brush", "filled"));
pub const PaintBrushArrowDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_brush_arrow_down", "filled"));
pub const PaintBrushArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_brush_arrow_up", "filled"));
pub const PaintBrushSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_brush_sparkle", "filled"));
pub const PaintBrushSubtract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_brush_subtract", "filled"));
pub const PaintBucket: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_bucket", "filled"));
pub const PaintBucketBrush: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_bucket_brush", "filled"));
pub const Pair: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pair", "filled"));
pub const PanelLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left", "filled"));
pub const PanelLeftAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_add", "filled"));
pub const PanelLeftContract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_contract", "filled"));
pub const PanelLeftExpand: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_expand", "filled"));
pub const PanelLeftFocusRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_focus_right", "filled"));
pub const PanelLeftHeader: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_header", "filled"));
pub const PanelLeftHeaderAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_header_add", "filled"));
pub const PanelLeftHeaderKey: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_header_key", "filled"));
pub const PanelLeftKey: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_key", "filled"));
pub const PanelLeftText: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_text", "filled"));
pub const PanelLeftTextAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_text_add", "filled"));
pub const PanelLeftTextDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_text_dismiss", "filled"));
pub const PanelRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_right", "filled"));
pub const PanelRightContract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_right_contract", "filled"));
pub const PanelRightCursor: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_right_cursor", "filled"));
pub const PanelRightGallery: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_right_gallery", "filled"));
pub const PanelTopGallery: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_top_gallery", "filled"));
pub const Password: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "password", "filled"));
pub const PasswordClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "password_clock", "filled"));
pub const Patch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "patch", "filled"));
pub const Patient: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "patient", "filled"));
pub const Pause: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pause", "filled"));
pub const PauseCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pause_circle", "filled"));
pub const Payment: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "payment", "filled"));
pub const PaymentWireless: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "payment_wireless", "filled"));
pub const Pen: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pen", "filled"));
pub const PenDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pen_dismiss", "filled"));
pub const PenOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pen_off", "filled"));
pub const PenProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pen_prohibited", "filled"));
pub const PenSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pen_sparkle", "filled"));
pub const PenSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pen_sync", "filled"));
pub const People: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people", "filled"));
pub const PeopleAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_add", "filled"));
pub const PeopleAudience: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_audience", "filled"));
pub const PeopleCall: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_call", "filled"));
pub const PeopleChat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_chat", "filled"));
pub const PeopleCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_checkmark", "filled"));
pub const PeopleCommunication: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_communication", "filled"));
pub const PeopleCommunity: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_community", "filled"));
pub const PeopleCommunityAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_community_add", "filled"));
pub const PeopleEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_edit", "filled"));
pub const PeopleError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_error", "filled"));
pub const PeopleInterwoven: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_interwoven", "filled"));
pub const PeopleLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_link", "filled"));
pub const PeopleList: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_list", "filled"));
pub const PeopleLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_lock", "filled"));
pub const PeopleMoney: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_money", "filled"));
pub const PeopleProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_prohibited", "filled"));
pub const PeopleQueue: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_queue", "filled"));
pub const PeopleSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_search", "filled"));
pub const PeopleSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_settings", "filled"));
pub const PeopleStar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_star", "filled"));
pub const PeopleSubtract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_subtract", "filled"));
pub const PeopleSwap: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_swap", "filled"));
pub const PeopleSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_sync", "filled"));
pub const PeopleTeam: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_team", "filled"));
pub const PeopleTeamAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_team_add", "filled"));
pub const PeopleTeamDelete: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_team_delete", "filled"));
pub const PeopleTeamToolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_team_toolbox", "filled"));
pub const Person: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person", "filled"));
pub const PersonAccounts: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_accounts", "filled"));
pub const PersonAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_add", "filled"));
pub const PersonAlert: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_alert", "filled"));
pub const PersonAlertOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_alert_off", "filled"));
pub const PersonArrowBack: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_arrow_back", "filled"));
pub const PersonArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_arrow_left", "filled"));
pub const PersonArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_arrow_right", "filled"));
pub const PersonAvailable: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_available", "filled"));
pub const PersonBoard: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_board", "filled"));
pub const PersonBoardAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_board_add", "filled"));
pub const PersonBriefcase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_briefcase", "filled"));
pub const PersonCall: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_call", "filled"));
pub const PersonChat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_chat", "filled"));
pub const PersonCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_circle", "filled"));
pub const PersonCircleOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_circle_off", "filled"));
pub const PersonClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_clock", "filled"));
pub const PersonDelete: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_delete", "filled"));
pub const PersonEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_edit", "filled"));
pub const PersonError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_error", "filled"));
pub const PersonFeedback: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_feedback", "filled"));
pub const PersonGuest: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_guest", "filled"));
pub const PersonHeadHint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_head_hint", "filled"));
pub const PersonHeart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_heart", "filled"));
pub const PersonHome: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_home", "filled"));
pub const PersonInfo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_info", "filled"));
pub const PersonKey: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_key", "filled"));
pub const PersonLightbulb: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_lightbulb", "filled"));
pub const PersonLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_link", "filled"));
pub const PersonLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_lock", "filled"));
pub const PersonMail: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_mail", "filled"));
pub const PersonMoney: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_money", "filled"));
pub const PersonNote: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_note", "filled"));
pub const PersonPasskey: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_passkey", "filled"));
pub const PersonPhone: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_phone", "filled"));
pub const PersonPill: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_pill", "filled"));
pub const PersonProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_prohibited", "filled"));
pub const PersonQuestionMark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_question_mark", "filled"));
pub const PersonRibbon: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_ribbon", "filled"));
pub const PersonSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_search", "filled"));
pub const PersonShield: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_shield", "filled"));
pub const PersonSoundSpatial: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_sound_spatial", "filled"));
pub const PersonSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_square", "filled"));
pub const PersonSquareAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_square_add", "filled"));
pub const PersonSquareCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_square_checkmark", "filled"));
pub const PersonStar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_star", "filled"));
pub const PersonStarburst: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_starburst", "filled"));
pub const PersonSubtract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_subtract", "filled"));
pub const PersonSupport: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_support", "filled"));
pub const PersonSwap: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_swap", "filled"));
pub const PersonSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_sync", "filled"));
pub const PersonTag: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_tag", "filled"));
pub const PersonTentative: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_tentative", "filled"));
pub const PersonVoice: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_voice", "filled"));
pub const PersonWalking: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_walking", "filled"));
pub const PersonWarning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_warning", "filled"));
pub const Phone: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone", "filled"));
pub const PhoneAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_add", "filled"));
pub const PhoneArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_arrow_right", "filled"));
pub const PhoneBriefcase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_briefcase", "filled"));
pub const PhoneChat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_chat", "filled"));
pub const PhoneCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_checkmark", "filled"));
pub const PhoneDesktop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_desktop", "filled"));
pub const PhoneDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_dismiss", "filled"));
pub const PhoneEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_edit", "filled"));
pub const PhoneFooterArrowDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_footer_arrow_down", "filled"));
pub const PhoneHeaderArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_header_arrow_up", "filled"));
pub const PhoneKey: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_key", "filled"));
pub const PhoneLaptop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_laptop", "filled"));
pub const PhoneLinkSetup: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_link_setup", "filled"));
pub const PhoneLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_lock", "filled"));
pub const PhoneMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_multiple", "filled"));
pub const PhoneMultipleSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_multiple_settings", "filled"));
pub const PhonePageHeader: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_page_header", "filled"));
pub const PhonePagination: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_pagination", "filled"));
pub const PhonePerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_person", "filled"));
pub const PhoneScreenTime: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_screen_time", "filled"));
pub const PhoneShake: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_shake", "filled"));
pub const PhoneSpanIn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_span_in", "filled"));
pub const PhoneSpanOut: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_span_out", "filled"));
pub const PhoneSpeaker: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_speaker", "filled"));
pub const PhoneStatusBar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_status_bar", "filled"));
pub const PhoneSubtract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_subtract", "filled"));
pub const PhoneTablet: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_tablet", "filled"));
pub const PhoneUpdate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_update", "filled"));
pub const PhoneUpdateCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_update_checkmark", "filled"));
pub const PhoneVerticalScroll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_vertical_scroll", "filled"));
pub const PhoneVibrate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_vibrate", "filled"));
pub const PhotoFilter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "photo_filter", "filled"));
pub const Pi: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pi", "filled"));
pub const PictureInPicture: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "picture_in_picture", "filled"));
pub const PictureInPictureEnter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "picture_in_picture_enter", "filled"));
pub const PictureInPictureExit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "picture_in_picture_exit", "filled"));
pub const Pill: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pill", "filled"));
pub const Pin: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pin", "filled"));
pub const PinOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pin_off", "filled"));
pub const Pipeline: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pipeline", "filled"));
pub const Pivot: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pivot", "filled"));
pub const Planet: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "planet", "filled"));
pub const PlantCattail: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plant_cattail", "filled"));
pub const PlantGrass: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plant_grass", "filled"));
pub const PlantRagweed: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plant_ragweed", "filled"));
pub const Play: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "play", "filled"));
pub const PlayCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "play_circle", "filled"));
pub const PlayCircleHint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "play_circle_hint", "filled"));
pub const PlayCircleHintHalf: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "play_circle_hint_half", "filled"));
pub const PlayCircleSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "play_circle_sparkle", "filled"));
pub const PlugConnected: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plug_connected", "filled"));
pub const PlugConnectedSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plug_connected_settings", "filled"));
pub const PlugDisconnected: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plug_disconnected", "filled"));
pub const PlugPuzzle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plug_puzzle", "filled"));
pub const PointScan: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "point_scan", "filled"));
pub const Poll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "poll", "filled"));
pub const PollHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "poll_horizontal", "filled"));
pub const PollOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "poll_off", "filled"));
pub const PortHdmi: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "port_hdmi", "filled"));
pub const PortMicroUsb: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "port_micro_usb", "filled"));
pub const PortUsbA: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "port_usb_a", "filled"));
pub const PortUsbC: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "port_usb_c", "filled"));
pub const PositionBackward: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "position_backward", "filled"));
pub const PositionForward: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "position_forward", "filled"));
pub const PositionToBack: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "position_to_back", "filled"));
pub const PositionToFront: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "position_to_front", "filled"));
pub const Power: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "power", "filled"));
pub const Predictions: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "predictions", "filled"));
pub const Premium: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "premium", "filled"));
pub const PremiumPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "premium_person", "filled"));
pub const PresenceAvailable: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presence_available", "filled"));
pub const PresenceAway: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presence_away", "filled"));
pub const PresenceBusy: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presence_busy", "filled"));
pub const PresenceDnd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presence_dnd", "filled"));
pub const Presenter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presenter", "filled"));
pub const PresenterOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presenter_off", "filled"));
pub const PreviewLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "preview_link", "filled"));
pub const Previous: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "previous", "filled"));
pub const PreviousFrame: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "previous_frame", "filled"));
pub const Print: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "print", "filled"));
pub const PrintAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "print_add", "filled"));
pub const Production: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "production", "filled"));
pub const ProductionCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "production_checkmark", "filled"));
pub const Prohibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "prohibited", "filled"));
pub const ProhibitedMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "prohibited_multiple", "filled"));
pub const ProjectionScreen: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "projection_screen", "filled"));
pub const ProjectionScreenDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "projection_screen_dismiss", "filled"));
pub const ProjectionScreenText: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "projection_screen_text", "filled"));
pub const Prompt: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "prompt", "filled"));
pub const ProtocolHandler: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "protocol_handler", "filled"));
pub const Pulse: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pulse", "filled"));
pub const PulseSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pulse_square", "filled"));
pub const PuzzleCube: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "puzzle_cube", "filled"));
pub const PuzzleCubePiece: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "puzzle_cube_piece", "filled"));
pub const PuzzlePiece: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "puzzle_piece", "filled"));
pub const QrCode: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "qr_code", "filled"));
pub const Question: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "question", "filled"));
pub const QuestionCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "question_circle", "filled"));
pub const Quiz: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "quiz", "filled"));
pub const QuizNew: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "quiz_new", "filled"));
pub const RadioButton: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "radio_button", "filled"));
pub const RatingMature: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rating_mature", "filled"));
pub const RatioOneToOne: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ratio_one_to_one", "filled"));
pub const ReOrder: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "re_order", "filled"));
pub const ReOrderDotsHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "re_order_dots_horizontal", "filled"));
pub const ReOrderDotsVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "re_order_dots_vertical", "filled"));
pub const ReOrderVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "re_order_vertical", "filled"));
pub const ReadAloud: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "read_aloud", "filled"));
pub const ReadingList: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "reading_list", "filled"));
pub const ReadingListAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "reading_list_add", "filled"));
pub const ReadingModeMobile: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "reading_mode_mobile", "filled"));
pub const RealEstate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "real_estate", "filled"));
pub const Receipt: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt", "filled"));
pub const ReceiptAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt_add", "filled"));
pub const ReceiptBag: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt_bag", "filled"));
pub const ReceiptCube: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt_cube", "filled"));
pub const ReceiptMoney: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt_money", "filled"));
pub const ReceiptPlay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt_play", "filled"));
pub const ReceiptSparkles: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt_sparkles", "filled"));
pub const Record: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "record", "filled"));
pub const RecordStop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "record_stop", "filled"));
pub const RectangleLandscape: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rectangle_landscape", "filled"));
pub const RectangleLandscapeHintCopy: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rectangle_landscape_hint_copy", "filled"));
pub const RectangleLandscapeSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rectangle_landscape_sparkle", "filled"));
pub const RectangleLandscapeSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rectangle_landscape_sync", "filled"));
pub const RectangleLandscapeSyncOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rectangle_landscape_sync_off", "filled"));
pub const RectanglePortrait: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rectangle_portrait", "filled"));
pub const RemixAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "remix_add", "filled"));
pub const Rename: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rename", "filled"));
pub const RenameA: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rename_a", "filled"));
pub const Replay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "replay", "filled"));
pub const Resize: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "resize", "filled"));
pub const ResizeImage: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "resize_image", "filled"));
pub const ResizeLarge: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "resize_large", "filled"));
pub const ResizeSmall: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "resize_small", "filled"));
pub const ResizeTable: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "resize_table", "filled"));
pub const ResizeVideo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "resize_video", "filled"));
pub const Reward: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "reward", "filled"));
pub const Rewind: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rewind", "filled"));
pub const Rhombus: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rhombus", "filled"));
pub const Ribbon: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ribbon", "filled"));
pub const RibbonAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ribbon_add", "filled"));
pub const RibbonOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ribbon_off", "filled"));
pub const RibbonStar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ribbon_star", "filled"));
pub const Road: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "road", "filled"));
pub const RoadCone: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "road_cone", "filled"));
pub const Rocket: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rocket", "filled"));
pub const RotateLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rotate_left", "filled"));
pub const RotateRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rotate_right", "filled"));
pub const Router: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "router", "filled"));
pub const RouterOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "router_off", "filled"));
pub const RowChild: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "row_child", "filled"));
pub const RowTriple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "row_triple", "filled"));
pub const Rss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rss", "filled"));
pub const Ruler: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ruler", "filled"));
pub const Run: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "run", "filled"));
pub const Sanitize: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sanitize", "filled"));
pub const Save: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "save", "filled"));
pub const SaveArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "save_arrow_right", "filled"));
pub const SaveCopy: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "save_copy", "filled"));
pub const SaveEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "save_edit", "filled"));
pub const SaveMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "save_multiple", "filled"));
pub const SaveSync: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "save_sync", "filled"));
pub const Savings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "savings", "filled"));
pub const ScaleFill: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scale_fill", "filled"));
pub const ScaleFit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scale_fit", "filled"));
pub const Scales: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scales", "filled"));
pub const Scan: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan", "filled"));
pub const ScanCamera: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_camera", "filled"));
pub const ScanDash: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_dash", "filled"));
pub const ScanObject: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_object", "filled"));
pub const ScanPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_person", "filled"));
pub const ScanQrCode: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_qr_code", "filled"));
pub const ScanTable: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_table", "filled"));
pub const ScanText: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_text", "filled"));
pub const ScanThumbUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_thumb_up", "filled"));
pub const ScanThumbUpOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_thumb_up_off", "filled"));
pub const ScanType: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_type", "filled"));
pub const ScanTypeCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_type_checkmark", "filled"));
pub const ScanTypeOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_type_off", "filled"));
pub const Scratchpad: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scratchpad", "filled"));
pub const ScreenSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "screen_search", "filled"));
pub const Screenshot: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "screenshot", "filled"));
pub const ScreenshotRecord: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "screenshot_record", "filled"));
pub const Script: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "script", "filled"));
pub const Search: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "search", "filled"));
pub const SearchInfo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "search_info", "filled"));
pub const SearchSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "search_sparkle", "filled"));
pub const SearchSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "search_square", "filled"));
pub const SearchVisual: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "search_visual", "filled"));
pub const Seat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "seat", "filled"));
pub const SeatAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "seat_add", "filled"));
pub const SelectAllOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "select_all_off", "filled"));
pub const SelectAllOn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "select_all_on", "filled"));
pub const SelectObject: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "select_object", "filled"));
pub const SelectObjectSkew: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "select_object_skew", "filled"));
pub const SelectObjectSkewDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "select_object_skew_dismiss", "filled"));
pub const SelectObjectSkewEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "select_object_skew_edit", "filled"));
pub const Send: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "send", "filled"));
pub const SendBeaker: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "send_beaker", "filled"));
pub const SendClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "send_clock", "filled"));
pub const SendCopy: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "send_copy", "filled"));
pub const SendPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "send_person", "filled"));
pub const SerialPort: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "serial_port", "filled"));
pub const SerialPortOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "serial_port_off", "filled"));
pub const Server: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "server", "filled"));
pub const ServerLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "server_link", "filled"));
pub const ServiceBell: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "service_bell", "filled"));
pub const Settings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "settings", "filled"));
pub const SettingsChat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "settings_chat", "filled"));
pub const SettingsCogMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "settings_cog_multiple", "filled"));
pub const ShapeExclude: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shape_exclude", "filled"));
pub const ShapeIntersect: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shape_intersect", "filled"));
pub const ShapeOrganic: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shape_organic", "filled"));
pub const ShapeSubtract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shape_subtract", "filled"));
pub const ShapeUnion: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shape_union", "filled"));
pub const Shapes: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shapes", "filled"));
pub const Share: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share", "filled"));
pub const ShareAndroid: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_android", "filled"));
pub const ShareCloseTray: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_close_tray", "filled"));
pub const ShareIos: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_ios", "filled"));
pub const ShareMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_multiple", "filled"));
pub const ShareScreenPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_screen_person", "filled"));
pub const ShareScreenPersonOverlay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_screen_person_overlay", "filled"));
pub const ShareScreenPersonOverlayInside: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_screen_person_overlay_inside", "filled"));
pub const ShareScreenPersonP: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_screen_person_p", "filled"));
pub const ShareScreenStart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_screen_start", "filled"));
pub const ShareScreenStop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_screen_stop", "filled"));
pub const Shield: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield", "filled"));
pub const ShieldAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_add", "filled"));
pub const ShieldArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_arrow_right", "filled"));
pub const ShieldBadge: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_badge", "filled"));
pub const ShieldCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_checkmark", "filled"));
pub const ShieldDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_dismiss", "filled"));
pub const ShieldError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_error", "filled"));
pub const ShieldGlobe: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_globe", "filled"));
pub const ShieldKeyhole: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_keyhole", "filled"));
pub const ShieldLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_lock", "filled"));
pub const ShieldProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_prohibited", "filled"));
pub const ShieldQuestion: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_question", "filled"));
pub const ShieldSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_settings", "filled"));
pub const ShieldTask: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_task", "filled"));
pub const Shifts: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts", "filled"));
pub const Shifts30Minutes: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_30_minutes", "filled"));
pub const ShiftsActivity: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_activity", "filled"));
pub const ShiftsAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_add", "filled"));
pub const ShiftsAvailability: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_availability", "filled"));
pub const ShiftsCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_checkmark", "filled"));
pub const ShiftsDay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_day", "filled"));
pub const ShiftsOpen: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_open", "filled"));
pub const ShiftsProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_prohibited", "filled"));
pub const ShiftsQuestionMark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_question_mark", "filled"));
pub const ShiftsTeam: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_team", "filled"));
pub const ShoppingBag: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag", "filled"));
pub const ShoppingBagAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_add", "filled"));
pub const ShoppingBagArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_arrow_left", "filled"));
pub const ShoppingBagCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_checkmark", "filled"));
pub const ShoppingBagDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_dismiss", "filled"));
pub const ShoppingBagPause: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_pause", "filled"));
pub const ShoppingBagPercent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_percent", "filled"));
pub const ShoppingBagPlay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_play", "filled"));
pub const ShoppingBagTag: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_tag", "filled"));
pub const Shortpick: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shortpick", "filled"));
pub const Showerhead: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "showerhead", "filled"));
pub const SignOut: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sign_out", "filled"));
pub const Signature: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "signature", "filled"));
pub const Sim: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sim", "filled"));
pub const SineWaveDots: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sine_wave_dots", "filled"));
pub const SkipBack10: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "skip_back_10", "filled"));
pub const SkipBack15: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "skip_back_15", "filled"));
pub const SkipForward10: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "skip_forward_10", "filled"));
pub const SkipForward15: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "skip_forward_15", "filled"));
pub const SkipForward30: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "skip_forward_30", "filled"));
pub const SkipForwardTab: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "skip_forward_tab", "filled"));
pub const SlashForward: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slash_forward", "filled"));
pub const Sleep: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sleep", "filled"));
pub const SlideAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_add", "filled"));
pub const SlideArrowForward: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_arrow_forward", "filled"));
pub const SlideArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_arrow_right", "filled"));
pub const SlideContent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_content", "filled"));
pub const SlideEraser: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_eraser", "filled"));
pub const SlideGrid: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_grid", "filled"));
pub const SlideHide: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_hide", "filled"));
pub const SlideLayout: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_layout", "filled"));
pub const SlideLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_link", "filled"));
pub const SlideMicrophone: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_microphone", "filled"));
pub const SlideMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_multiple", "filled"));
pub const SlideMultipleArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_multiple_arrow_right", "filled"));
pub const SlideMultipleSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_multiple_search", "filled"));
pub const SlidePlay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_play", "filled"));
pub const SlideRecord: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_record", "filled"));
pub const SlideSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_search", "filled"));
pub const SlideSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_settings", "filled"));
pub const SlideSize: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_size", "filled"));
pub const SlideText: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text", "filled"));
pub const SlideTextCall: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_call", "filled"));
pub const SlideTextCursor: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_cursor", "filled"));
pub const SlideTextEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_edit", "filled"));
pub const SlideTextMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_multiple", "filled"));
pub const SlideTextPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_person", "filled"));
pub const SlideTextSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_sparkle", "filled"));
pub const SlideTextTitle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_title", "filled"));
pub const SlideTextTitleAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_title_add", "filled"));
pub const SlideTextTitleCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_title_checkmark", "filled"));
pub const SlideTextTitleEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_title_edit", "filled"));
pub const SlideTransition: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_transition", "filled"));
pub const Smartwatch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "smartwatch", "filled"));
pub const SmartwatchDot: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "smartwatch_dot", "filled"));
pub const Snooze: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "snooze", "filled"));
pub const SoundSource: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sound_source", "filled"));
pub const SoundWaveCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sound_wave_circle", "filled"));
pub const SoundWaveCircleAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sound_wave_circle_add", "filled"));
pub const SoundWaveCircleSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sound_wave_circle_sparkle", "filled"));
pub const SoundWaveCircleSparkleOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sound_wave_circle_sparkle_off", "filled"));
pub const SoundWaveCircleSubtract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sound_wave_circle_subtract", "filled"));
pub const Space3d: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "space_3d", "filled"));
pub const Spacebar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "spacebar", "filled"));
pub const Sparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sparkle", "filled"));
pub const SparkleAction: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sparkle_action", "filled"));
pub const SparkleCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sparkle_circle", "filled"));
pub const SparkleCircleOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sparkle_circle_off", "filled"));
pub const SparkleInfo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sparkle_info", "filled"));
pub const SparkleOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sparkle_off", "filled"));
pub const SpatulaSpoon: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "spatula_spoon", "filled"));
pub const Speaker0: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_0", "filled"));
pub const Speaker1: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_1", "filled"));
pub const Speaker2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_2", "filled"));
pub const SpeakerBluetooth: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_bluetooth", "filled"));
pub const SpeakerBox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_box", "filled"));
pub const SpeakerEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_edit", "filled"));
pub const SpeakerMute: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_mute", "filled"));
pub const SpeakerOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_off", "filled"));
pub const SpeakerSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_settings", "filled"));
pub const SpeakerUsb: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_usb", "filled"));
pub const SplitHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "split_horizontal", "filled"));
pub const SplitVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "split_vertical", "filled"));
pub const Sport: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport", "filled"));
pub const SportAmericanFootball: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_american_football", "filled"));
pub const SportBaseball: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_baseball", "filled"));
pub const SportBasketball: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_basketball", "filled"));
pub const SportCricketBall: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_cricket_ball", "filled"));
pub const SportCricketBat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_cricket_bat", "filled"));
pub const SportHockey: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_hockey", "filled"));
pub const SportSoccer: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_soccer", "filled"));
pub const Square: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square", "filled"));
pub const SquareArrowForward: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_arrow_forward", "filled"));
pub const SquareDovetailJoint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_dovetail_joint", "filled"));
pub const SquareHint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_hint", "filled"));
pub const SquareHintApps: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_hint_apps", "filled"));
pub const SquareHintHexagon: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_hint_hexagon", "filled"));
pub const SquareHintSparkles: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_hint_sparkles", "filled"));
pub const SquareMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_multiple", "filled"));
pub const SquareShadow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_shadow", "filled"));
pub const SquareTextArrowRepeatAll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_text_arrow_repeat_all", "filled"));
pub const Stack: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stack", "filled"));
pub const StackAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stack_add", "filled"));
pub const StackArrowForward: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stack_arrow_forward", "filled"));
pub const StackOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stack_off", "filled"));
pub const StackStar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stack_star", "filled"));
pub const StackVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stack_vertical", "filled"));
pub const Star: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star", "filled"));
pub const StarAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_add", "filled"));
pub const StarArrowBack: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_arrow_back", "filled"));
pub const StarArrowRightEnd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_arrow_right_end", "filled"));
pub const StarArrowRightStart: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_arrow_right_start", "filled"));
pub const StarCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_checkmark", "filled"));
pub const StarDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_dismiss", "filled"));
pub const StarEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_edit", "filled"));
pub const StarEmphasis: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_emphasis", "filled"));
pub const StarHalf: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_half", "filled"));
pub const StarLineHorizontal3: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_line_horizontal_3", "filled"));
pub const StarOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_off", "filled"));
pub const StarOneQuarter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_one_quarter", "filled"));
pub const StarProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_prohibited", "filled"));
pub const StarSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_settings", "filled"));
pub const StarThreeQuarter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_three_quarter", "filled"));
pub const Status: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "status", "filled"));
pub const Step: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "step", "filled"));
pub const Steps: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "steps", "filled"));
pub const Stethoscope: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stethoscope", "filled"));
pub const Sticker: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sticker", "filled"));
pub const StickerAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sticker_add", "filled"));
pub const Stop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stop", "filled"));
pub const Storage: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "storage", "filled"));
pub const StoreMicrosoft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "store_microsoft", "filled"));
pub const Stream: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stream", "filled"));
pub const StreetSign: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "street_sign", "filled"));
pub const StyleGuide: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "style_guide", "filled"));
pub const SubGrid: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sub_grid", "filled"));
pub const Subtitles: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "subtitles", "filled"));
pub const Subtract: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "subtract", "filled"));
pub const SubtractCircle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "subtract_circle", "filled"));
pub const SubtractParentheses: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "subtract_parentheses", "filled"));
pub const SubtractSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "subtract_square", "filled"));
pub const SurfaceEarbuds: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "surface_earbuds", "filled"));
pub const SurfaceHub: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "surface_hub", "filled"));
pub const SwimmingPool: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "swimming_pool", "filled"));
pub const SwipeDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "swipe_down", "filled"));
pub const SwipeRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "swipe_right", "filled"));
pub const SwipeUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "swipe_up", "filled"));
pub const Symbols: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "symbols", "filled"));
pub const Syringe: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "syringe", "filled"));
pub const System: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "system", "filled"));
pub const Tab: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab", "filled"));
pub const TabAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_add", "filled"));
pub const TabArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_arrow_left", "filled"));
pub const TabDesktop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop", "filled"));
pub const TabDesktopArrowClockwise: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_arrow_clockwise", "filled"));
pub const TabDesktopBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_bottom", "filled"));
pub const TabDesktopImage: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_image", "filled"));
pub const TabDesktopLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_link", "filled"));
pub const TabDesktopMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_multiple", "filled"));
pub const TabDesktopMultipleBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_multiple_bottom", "filled"));
pub const TabDesktopMultipleSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_multiple_sparkle", "filled"));
pub const TabDesktopSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_search", "filled"));
pub const TabGroup: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_group", "filled"));
pub const TabInPrivate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_in_private", "filled"));
pub const TabInprivateAccount: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_inprivate_account", "filled"));
pub const TabProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_prohibited", "filled"));
pub const TabShieldDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_shield_dismiss", "filled"));
pub const Table: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table", "filled"));
pub const TableAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_add", "filled"));
pub const TableAltText: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_alt_text", "filled"));
pub const TableArrowRepeatAll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_arrow_repeat_all", "filled"));
pub const TableArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_arrow_up", "filled"));
pub const TableBottomRow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_bottom_row", "filled"));
pub const TableCellAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_add", "filled"));
pub const TableCellCenter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_center", "filled"));
pub const TableCellCenterArrowRepeatAll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_center_arrow_repeat_all", "filled"));
pub const TableCellCenterEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_center_edit", "filled"));
pub const TableCellCenterLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_center_link", "filled"));
pub const TableCellCenterSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_center_search", "filled"));
pub const TableCellCross: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_cross", "filled"));
pub const TableCellCrossBrush: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_cross_brush", "filled"));
pub const TableCellEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_edit", "filled"));
pub const TableCellsMerge: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cells_merge", "filled"));
pub const TableCellsSplit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cells_split", "filled"));
pub const TableColumnTopBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_column_top_bottom", "filled"));
pub const TableColumnTopBottomArrowRepeatAll: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_column_top_bottom_arrow_repeat_all", "filled"));
pub const TableColumnTopBottomEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_column_top_bottom_edit", "filled"));
pub const TableColumnTopBottomLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_column_top_bottom_link", "filled"));
pub const TableColumnTopBottomSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_column_top_bottom_search", "filled"));
pub const TableCursor: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cursor", "filled"));
pub const TableDeleteColumn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_delete_column", "filled"));
pub const TableDeleteRow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_delete_row", "filled"));
pub const TableDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_dismiss", "filled"));
pub const TableEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_edit", "filled"));
pub const TableFreezeColumn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_freeze_column", "filled"));
pub const TableFreezeColumnAndRow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_freeze_column_and_row", "filled"));
pub const TableFreezeColumnAndRowDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_freeze_column_and_row_dismiss", "filled"));
pub const TableFreezeColumnDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_freeze_column_dismiss", "filled"));
pub const TableFreezeRow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_freeze_row", "filled"));
pub const TableFreezeRowDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_freeze_row_dismiss", "filled"));
pub const TableInsertColumn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_insert_column", "filled"));
pub const TableInsertRow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_insert_row", "filled"));
pub const TableLightning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_lightning", "filled"));
pub const TableLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_link", "filled"));
pub const TableLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_lock", "filled"));
pub const TableMoveAbove: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_move_above", "filled"));
pub const TableMoveBelow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_move_below", "filled"));
pub const TableMoveLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_move_left", "filled"));
pub const TableMoveRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_move_right", "filled"));
pub const TableMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_multiple", "filled"));
pub const TableOffset: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_offset", "filled"));
pub const TableOffsetAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_offset_add", "filled"));
pub const TableOffsetLessThanOrEqualTo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_offset_less_than_or_equal_to", "filled"));
pub const TableOffsetSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_offset_settings", "filled"));
pub const TableResizeColumn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_resize_column", "filled"));
pub const TableResizeRow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_resize_row", "filled"));
pub const TableSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_search", "filled"));
pub const TableSelectRange: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_select_range", "filled"));
pub const TableSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_settings", "filled"));
pub const TableSimple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_simple", "filled"));
pub const TableSimpleCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_simple_checkmark", "filled"));
pub const TableSimpleExclude: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_simple_exclude", "filled"));
pub const TableSimpleInclude: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_simple_include", "filled"));
pub const TableSimpleMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_simple_multiple", "filled"));
pub const TableSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_sparkle", "filled"));
pub const TableStackAbove: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_stack_above", "filled"));
pub const TableStackBelow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_stack_below", "filled"));
pub const TableStackLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_stack_left", "filled"));
pub const TableStackRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_stack_right", "filled"));
pub const TableSwitch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_switch", "filled"));
pub const Tablet: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tablet", "filled"));
pub const TabletLaptop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tablet_laptop", "filled"));
pub const TabletSpeaker: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tablet_speaker", "filled"));
pub const Tabs: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tabs", "filled"));
pub const Tag: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag", "filled"));
pub const TagAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_add", "filled"));
pub const TagDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_dismiss", "filled"));
pub const TagEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_edit", "filled"));
pub const TagError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_error", "filled"));
pub const TagLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_lock", "filled"));
pub const TagLockAccent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_lock_accent", "filled"));
pub const TagMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_multiple", "filled"));
pub const TagOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_off", "filled"));
pub const TagPercent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_percent", "filled"));
pub const TagQuestionMark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_question_mark", "filled"));
pub const TagReset: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_reset", "filled"));
pub const TagSearch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_search", "filled"));
pub const TapDouble: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tap_double", "filled"));
pub const TapSingle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tap_single", "filled"));
pub const Target: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "target", "filled"));
pub const TargetAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "target_add", "filled"));
pub const TargetArrow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "target_arrow", "filled"));
pub const TargetDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "target_dismiss", "filled"));
pub const TargetEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "target_edit", "filled"));
pub const TargetSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "target_sparkle", "filled"));
pub const TaskListAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_add", "filled"));
pub const TaskListLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_ltr", "filled"));
pub const TaskListRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_rtl", "filled"));
pub const TaskListSquareAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_square_add", "filled"));
pub const TaskListSquareDatabase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_square_database", "filled"));
pub const TaskListSquareLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_square_ltr", "filled"));
pub const TaskListSquarePerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_square_person", "filled"));
pub const TaskListSquareRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_square_rtl", "filled"));
pub const TaskListSquareSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_square_sparkle", "filled"));
pub const TasksApp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tasks_app", "filled"));
pub const Teaching: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "teaching", "filled"));
pub const TeardropBottomRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "teardrop_bottom_right", "filled"));
pub const Teddy: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "teddy", "filled"));
pub const Temperature: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "temperature", "filled"));
pub const TemperatureDegreeCelsius: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "temperature_degree_celsius", "filled"));
pub const TemperatureDegreeFahrenheit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "temperature_degree_fahrenheit", "filled"));
pub const Tent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tent", "filled"));
pub const TetrisApp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tetris_app", "filled"));
pub const TextAddSpaceAfter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_add_space_after", "filled"));
pub const TextAddSpaceBefore: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_add_space_before", "filled"));
pub const TextAddT: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_add_t", "filled"));
pub const TextAlignCenter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_center", "filled"));
pub const TextAlignCenterRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_center_rotate_270", "filled"));
pub const TextAlignCenterRotate90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_center_rotate_90", "filled"));
pub const TextAlignDistributed: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_distributed", "filled"));
pub const TextAlignDistributedEvenly: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_distributed_evenly", "filled"));
pub const TextAlignDistributedVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_distributed_vertical", "filled"));
pub const TextAlignJustify: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify", "filled"));
pub const TextAlignJustifyLow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify_low", "filled"));
pub const TextAlignJustifyLow90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify_low_90", "filled"));
pub const TextAlignJustifyLowRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify_low_rotate_270", "filled"));
pub const TextAlignJustifyLowRotate90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify_low_rotate_90", "filled"));
pub const TextAlignJustifyRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify_rotate_270", "filled"));
pub const TextAlignJustifyRotate90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify_rotate_90", "filled"));
pub const TextAlignLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_left", "filled"));
pub const TextAlignLeftRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_left_rotate_270", "filled"));
pub const TextAlignLeftRotate90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_left_rotate_90", "filled"));
pub const TextAlignRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_right", "filled"));
pub const TextAlignRightRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_right_rotate_270", "filled"));
pub const TextAlignRightRotate90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_right_rotate_90", "filled"));
pub const TextArrowDownRightColumn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_arrow_down_right_column", "filled"));
pub const TextBold: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bold", "filled"));
pub const TextBoxSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_box_settings", "filled"));
pub const TextBulletList: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list", "filled"));
pub const TextBulletList270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_270", "filled"));
pub const TextBulletList90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_90", "filled"));
pub const TextBulletListAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_add", "filled"));
pub const TextBulletListLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_ltr", "filled"));
pub const TextBulletListLtr90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_ltr_90", "filled"));
pub const TextBulletListLtrRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_ltr_rotate_270", "filled"));
pub const TextBulletListRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_rtl", "filled"));
pub const TextBulletListSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_square", "filled"));
pub const TextBulletListSquareClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_square_clock", "filled"));
pub const TextBulletListSquareEdit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_square_edit", "filled"));
pub const TextBulletListSquareSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_square_sparkle", "filled"));
pub const TextBulletListSquareWarning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_square_warning", "filled"));
pub const TextBulletListTree: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_tree", "filled"));
pub const TextCaseLowercase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_case_lowercase", "filled"));
pub const TextCaseTitle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_case_title", "filled"));
pub const TextCaseUppercase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_case_uppercase", "filled"));
pub const TextChangeCase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_change_case", "filled"));
pub const TextClearFormatting: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_clear_formatting", "filled"));
pub const TextCollapse: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_collapse", "filled"));
pub const TextColor: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_color", "filled"));
pub const TextColorAccent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_color_accent", "filled"));
pub const TextColumnOne: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_one", "filled"));
pub const TextColumnOneNarrow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_one_narrow", "filled"));
pub const TextColumnOneSemiNarrow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_one_semi_narrow", "filled"));
pub const TextColumnOneWide: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_one_wide", "filled"));
pub const TextColumnOneWideLightning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_one_wide_lightning", "filled"));
pub const TextColumnThree: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_three", "filled"));
pub const TextColumnTwo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_two", "filled"));
pub const TextColumnTwoLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_two_left", "filled"));
pub const TextColumnTwoRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_two_right", "filled"));
pub const TextColumnWide: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_wide", "filled"));
pub const TextContinuous: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_continuous", "filled"));
pub const TextDensity: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_density", "filled"));
pub const TextDescription: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_description", "filled"));
pub const TextDescriptionLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_description_ltr", "filled"));
pub const TextDescriptionRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_description_rtl", "filled"));
pub const TextDirectionHorizontalLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_horizontal_left", "filled"));
pub const TextDirectionHorizontalLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_horizontal_ltr", "filled"));
pub const TextDirectionHorizontalRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_horizontal_right", "filled"));
pub const TextDirectionHorizontalRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_horizontal_rtl", "filled"));
pub const TextDirectionRotate270Right: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_270_right", "filled"));
pub const TextDirectionRotate315Right: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_315_right", "filled"));
pub const TextDirectionRotate45Right: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_45_right", "filled"));
pub const TextDirectionRotate90Left: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_90_left", "filled"));
pub const TextDirectionRotate90Ltr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_90_ltr", "filled"));
pub const TextDirectionRotate90Right: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_90_right", "filled"));
pub const TextDirectionRotate90Rtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_90_rtl", "filled"));
pub const TextDirectionVertical: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_vertical", "filled"));
pub const TextEditStyle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_edit_style", "filled"));
pub const TextEffects: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_effects", "filled"));
pub const TextEffectsSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_effects_sparkle", "filled"));
pub const TextExpand: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_expand", "filled"));
pub const TextField: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_field", "filled"));
pub const TextFirstLine: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_first_line", "filled"));
pub const TextFont: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_font", "filled"));
pub const TextFontInfo: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_font_info", "filled"));
pub const TextFontSize: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_font_size", "filled"));
pub const TextFontSizeOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_font_size_off", "filled"));
pub const TextFootnote: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_footnote", "filled"));
pub const TextGrammarArrowLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_arrow_left", "filled"));
pub const TextGrammarArrowRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_arrow_right", "filled"));
pub const TextGrammarCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_checkmark", "filled"));
pub const TextGrammarDismiss: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_dismiss", "filled"));
pub const TextGrammarLightning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_lightning", "filled"));
pub const TextGrammarSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_settings", "filled"));
pub const TextGrammarWand: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_wand", "filled"));
pub const TextHanging: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_hanging", "filled"));
pub const TextHeader1: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_1", "filled"));
pub const TextHeader1Lines: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_1_lines", "filled"));
pub const TextHeader1LinesCaret: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_1_lines_caret", "filled"));
pub const TextHeader2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_2", "filled"));
pub const TextHeader2Lines: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_2_lines", "filled"));
pub const TextHeader2LinesCaret: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_2_lines_caret", "filled"));
pub const TextHeader3: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_3", "filled"));
pub const TextHeader3Lines: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_3_lines", "filled"));
pub const TextHeader3LinesCaret: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_3_lines_caret", "filled"));
pub const TextHeader4: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_4", "filled"));
pub const TextHeader4LinesCaret: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_4_lines_caret", "filled"));
pub const TextHeader5: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_5", "filled"));
pub const TextHeader6: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_6", "filled"));
pub const TextIndentDecrease: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease", "filled"));
pub const TextIndentDecreaseLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_ltr", "filled"));
pub const TextIndentDecreaseLtr90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_ltr_90", "filled"));
pub const TextIndentDecreaseLtrRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_ltr_rotate_270", "filled"));
pub const TextIndentDecreaseRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_rotate_270", "filled"));
pub const TextIndentDecreaseRotate90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_rotate_90", "filled"));
pub const TextIndentDecreaseRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_rtl", "filled"));
pub const TextIndentDecreaseRtl90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_rtl_90", "filled"));
pub const TextIndentDecreaseRtlRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_rtl_rotate_270", "filled"));
pub const TextIndentIncrease: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase", "filled"));
pub const TextIndentIncreaseLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_ltr", "filled"));
pub const TextIndentIncreaseLtr90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_ltr_90", "filled"));
pub const TextIndentIncreaseLtrRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_ltr_rotate_270", "filled"));
pub const TextIndentIncreaseRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_rotate_270", "filled"));
pub const TextIndentIncreaseRotate90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_rotate_90", "filled"));
pub const TextIndentIncreaseRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_rtl", "filled"));
pub const TextIndentIncreaseRtl90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_rtl_90", "filled"));
pub const TextIndentIncreaseRtlRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_rtl_rotate_270", "filled"));
pub const TextItalic: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_italic", "filled"));
pub const TextLineSpacing: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_line_spacing", "filled"));
pub const TextListAbcLowercaseLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_list_abc_lowercase_ltr", "filled"));
pub const TextListAbcUppercaseLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_list_abc_uppercase_ltr", "filled"));
pub const TextListRomanNumeralLowercase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_list_roman_numeral_lowercase", "filled"));
pub const TextListRomanNumeralUppercase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_list_roman_numeral_uppercase", "filled"));
pub const TextMore: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_more", "filled"));
pub const TextNumberFormat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_format", "filled"));
pub const TextNumberListLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_ltr", "filled"));
pub const TextNumberListLtr90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_ltr_90", "filled"));
pub const TextNumberListLtrRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_ltr_rotate_270", "filled"));
pub const TextNumberListRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_rotate_270", "filled"));
pub const TextNumberListRotate90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_rotate_90", "filled"));
pub const TextNumberListRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_rtl", "filled"));
pub const TextNumberListRtl90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_rtl_90", "filled"));
pub const TextNumberListRtlRotate270: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_rtl_rotate_270", "filled"));
pub const TextParagraph: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_paragraph", "filled"));
pub const TextParagraphDirection: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_paragraph_direction", "filled"));
pub const TextParagraphDirectionLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_paragraph_direction_left", "filled"));
pub const TextParagraphDirectionRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_paragraph_direction_right", "filled"));
pub const TextPercent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_percent", "filled"));
pub const TextPositionBehind: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_behind", "filled"));
pub const TextPositionFront: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_front", "filled"));
pub const TextPositionLine: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_line", "filled"));
pub const TextPositionSquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_square", "filled"));
pub const TextPositionSquareLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_square_left", "filled"));
pub const TextPositionSquareRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_square_right", "filled"));
pub const TextPositionThrough: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_through", "filled"));
pub const TextPositionTight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_tight", "filled"));
pub const TextPositionTopBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_top_bottom", "filled"));
pub const TextProofingTools: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_proofing_tools", "filled"));
pub const TextQuote: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_quote", "filled"));
pub const TextQuoteOpening: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_quote_opening", "filled"));
pub const TextSortAscending: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_sort_ascending", "filled"));
pub const TextSortDescending: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_sort_descending", "filled"));
pub const TextStrikethrough: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_strikethrough", "filled"));
pub const TextSubscript: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_subscript", "filled"));
pub const TextSuperscript: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_superscript", "filled"));
pub const TextT: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_t", "filled"));
pub const TextUnderline: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_underline", "filled"));
pub const TextUnderlineCharacterU: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_underline_character_u", "filled"));
pub const TextUnderlineDouble: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_underline_double", "filled"));
pub const TextWordCount: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_word_count", "filled"));
pub const TextWrap: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_wrap", "filled"));
pub const TextWrapOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_wrap_off", "filled"));
pub const Textbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox", "filled"));
pub const TextboxAlignBottom: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_bottom", "filled"));
pub const TextboxAlignBottomCenter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_bottom_center", "filled"));
pub const TextboxAlignBottomLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_bottom_left", "filled"));
pub const TextboxAlignBottomRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_bottom_right", "filled"));
pub const TextboxAlignBottomRotate90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_bottom_rotate_90", "filled"));
pub const TextboxAlignCenter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_center", "filled"));
pub const TextboxAlignMiddle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_middle", "filled"));
pub const TextboxAlignMiddleLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_middle_left", "filled"));
pub const TextboxAlignMiddleRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_middle_right", "filled"));
pub const TextboxAlignMiddleRotate90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_middle_rotate_90", "filled"));
pub const TextboxAlignTop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_top", "filled"));
pub const TextboxAlignTopCenter: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_top_center", "filled"));
pub const TextboxAlignTopLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_top_left", "filled"));
pub const TextboxAlignTopRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_top_right", "filled"));
pub const TextboxAlignTopRotate90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_top_rotate_90", "filled"));
pub const TextboxCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_checkmark", "filled"));
pub const TextboxMore: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_more", "filled"));
pub const TextboxRotate90: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_rotate_90", "filled"));
pub const TextboxSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_settings", "filled"));
pub const Thinking: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "thinking", "filled"));
pub const ThreatActor: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "threat_actor", "filled"));
pub const ThumbDislike: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "thumb_dislike", "filled"));
pub const ThumbLike: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "thumb_like", "filled"));
pub const ThumbLikeDislike: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "thumb_like_dislike", "filled"));
pub const TicketDiagonal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ticket_diagonal", "filled"));
pub const TicketHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ticket_horizontal", "filled"));
pub const TimeAndWeather: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "time_and_weather", "filled"));
pub const TimePicker: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "time_picker", "filled"));
pub const Timeline: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "timeline", "filled"));
pub const Timer: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "timer", "filled"));
pub const Timer10: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "timer_10", "filled"));
pub const Timer2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "timer_2", "filled"));
pub const Timer3: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "timer_3", "filled"));
pub const TimerOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "timer_off", "filled"));
pub const ToggleLeft: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "toggle_left", "filled"));
pub const ToggleMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "toggle_multiple", "filled"));
pub const ToggleRight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "toggle_right", "filled"));
pub const Toolbox: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "toolbox", "filled"));
pub const TooltipQuote: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tooltip_quote", "filled"));
pub const TooltipQuoteOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tooltip_quote_off", "filled"));
pub const TopSpeed: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "top_speed", "filled"));
pub const Translate: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "translate", "filled"));
pub const TranslateAuto: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "translate_auto", "filled"));
pub const TranslateOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "translate_off", "filled"));
pub const Transmission: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "transmission", "filled"));
pub const TransparencySquare: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "transparency_square", "filled"));
pub const TrayItemAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tray_item_add", "filled"));
pub const TrayItemRemove: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tray_item_remove", "filled"));
pub const TreeDeciduous: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tree_deciduous", "filled"));
pub const Triangle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "triangle", "filled"));
pub const TriangleDown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "triangle_down", "filled"));
pub const Trophy: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "trophy", "filled"));
pub const TrophyLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "trophy_lock", "filled"));
pub const TrophyOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "trophy_off", "filled"));
pub const Tv: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tv", "filled"));
pub const TvUsb: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tv_usb", "filled"));
pub const Umbrella: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "umbrella", "filled"));
pub const UninstallApp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "uninstall_app", "filled"));
pub const Usb: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "usb", "filled"));
pub const UsbOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "usb_off", "filled"));
pub const UsbPlug: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "usb_plug", "filled"));
pub const UsbStick: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "usb_stick", "filled"));
pub const Vault: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vault", "filled"));
pub const VehicleBicycle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_bicycle", "filled"));
pub const VehicleBus: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_bus", "filled"));
pub const VehicleCab: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_cab", "filled"));
pub const VehicleCableCar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_cable_car", "filled"));
pub const VehicleCar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car", "filled"));
pub const VehicleCarCollision: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car_collision", "filled"));
pub const VehicleCarParking: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car_parking", "filled"));
pub const VehicleCarProfile: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car_profile", "filled"));
pub const VehicleCarProfileLtr: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car_profile_ltr", "filled"));
pub const VehicleCarProfileLtrClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car_profile_ltr_clock", "filled"));
pub const VehicleCarProfileRtl: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car_profile_rtl", "filled"));
pub const VehicleMotorcycle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_motorcycle", "filled"));
pub const VehicleShip: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_ship", "filled"));
pub const VehicleSubway: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_subway", "filled"));
pub const VehicleSubwayClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_subway_clock", "filled"));
pub const VehicleTractor: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_tractor", "filled"));
pub const VehicleTruck: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_truck", "filled"));
pub const VehicleTruckBag: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_truck_bag", "filled"));
pub const VehicleTruckCheckmark: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_truck_checkmark", "filled"));
pub const VehicleTruckCube: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_truck_cube", "filled"));
pub const VehicleTruckProfile: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_truck_profile", "filled"));
pub const Video: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video", "filled"));
pub const Video360: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_360", "filled"));
pub const VideoAdd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_add", "filled"));
pub const VideoBackgroundEffect: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_background_effect", "filled"));
pub const VideoBackgroundEffectHorizontal: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_background_effect_horizontal", "filled"));
pub const VideoBluetooth: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_bluetooth", "filled"));
pub const VideoChat: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_chat", "filled"));
pub const VideoClip: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_clip", "filled"));
pub const VideoClipMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_clip_multiple", "filled"));
pub const VideoClipOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_clip_off", "filled"));
pub const VideoClipOptimize: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_clip_optimize", "filled"));
pub const VideoClipWand: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_clip_wand", "filled"));
pub const VideoLink: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_link", "filled"));
pub const VideoMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_multiple", "filled"));
pub const VideoOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_off", "filled"));
pub const VideoPerson: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person", "filled"));
pub const VideoPersonCall: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_call", "filled"));
pub const VideoPersonClock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_clock", "filled"));
pub const VideoPersonOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_off", "filled"));
pub const VideoPersonPulse: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_pulse", "filled"));
pub const VideoPersonSparkle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_sparkle", "filled"));
pub const VideoPersonSparkleOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_sparkle_off", "filled"));
pub const VideoPersonStar: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_star", "filled"));
pub const VideoPersonStarOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_star_off", "filled"));
pub const VideoPlayPause: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_play_pause", "filled"));
pub const VideoProhibited: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_prohibited", "filled"));
pub const VideoSecurity: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_security", "filled"));
pub const VideoSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_settings", "filled"));
pub const VideoShort: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_short", "filled"));
pub const VideoShortMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_short_multiple", "filled"));
pub const VideoSwitch: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_switch", "filled"));
pub const VideoUsb: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_usb", "filled"));
pub const ViewDesktop: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "view_desktop", "filled"));
pub const ViewDesktopMobile: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "view_desktop_mobile", "filled"));
pub const Vip: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vip", "filled"));
pub const VirtualNetwork: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "virtual_network", "filled"));
pub const Voicemail: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "voicemail", "filled"));
pub const VoicemailShield: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "voicemail_shield", "filled"));
pub const Vote: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vote", "filled"));
pub const WalkieTalkie: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "walkie_talkie", "filled"));
pub const Wallet: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wallet", "filled"));
pub const WalletCreditCard: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wallet_credit_card", "filled"));
pub const Wallpaper: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wallpaper", "filled"));
pub const Wand: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wand", "filled"));
pub const Warning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "warning", "filled"));
pub const WarningLockOpen: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "warning_lock_open", "filled"));
pub const Washer: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "washer", "filled"));
pub const Water: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "water", "filled"));
pub const WeatherBlowingSnow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_blowing_snow", "filled"));
pub const WeatherCloudy: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_cloudy", "filled"));
pub const WeatherDrizzle: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_drizzle", "filled"));
pub const WeatherDuststorm: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_duststorm", "filled"));
pub const WeatherFog: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_fog", "filled"));
pub const WeatherHailDay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_hail_day", "filled"));
pub const WeatherHailNight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_hail_night", "filled"));
pub const WeatherHaze: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_haze", "filled"));
pub const WeatherHumidity: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_humidity", "filled"));
pub const WeatherMoon: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_moon", "filled"));
pub const WeatherMoonOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_moon_off", "filled"));
pub const WeatherPartlyCloudyDay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_partly_cloudy_day", "filled"));
pub const WeatherPartlyCloudyNight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_partly_cloudy_night", "filled"));
pub const WeatherRain: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_rain", "filled"));
pub const WeatherRainShowersDay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_rain_showers_day", "filled"));
pub const WeatherRainShowersNight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_rain_showers_night", "filled"));
pub const WeatherRainSnow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_rain_snow", "filled"));
pub const WeatherSnow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_snow", "filled"));
pub const WeatherSnowShowerDay: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_snow_shower_day", "filled"));
pub const WeatherSnowShowerNight: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_snow_shower_night", "filled"));
pub const WeatherSnowflake: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_snowflake", "filled"));
pub const WeatherSqualls: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_squalls", "filled"));
pub const WeatherSunny: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_sunny", "filled"));
pub const WeatherSunnyHigh: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_sunny_high", "filled"));
pub const WeatherSunnyLow: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_sunny_low", "filled"));
pub const WeatherThunderstorm: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_thunderstorm", "filled"));
pub const WebAsset: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "web_asset", "filled"));
pub const WheelchairAccess: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wheelchair_access", "filled"));
pub const Whiteboard: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "whiteboard", "filled"));
pub const WhiteboardOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "whiteboard_off", "filled"));
pub const Wifi1: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_1", "filled"));
pub const Wifi2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_2", "filled"));
pub const Wifi3: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_3", "filled"));
pub const Wifi4: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_4", "filled"));
pub const WifiLock: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_lock", "filled"));
pub const WifiOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_off", "filled"));
pub const WifiWarning: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_warning", "filled"));
pub const Window: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window", "filled"));
pub const WindowAd: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_ad", "filled"));
pub const WindowApps: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_apps", "filled"));
pub const WindowArrowUp: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_arrow_up", "filled"));
pub const WindowBrush: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_brush", "filled"));
pub const WindowDatabase: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_database", "filled"));
pub const WindowDevTools: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_dev_tools", "filled"));
pub const WindowFingerprint: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_fingerprint", "filled"));
pub const WindowMultiple: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_multiple", "filled"));
pub const WindowMultipleOff: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_multiple_off", "filled"));
pub const WindowNew: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_new", "filled"));
pub const WindowNewRotate180: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_new_rotate_180", "filled"));
pub const WindowShield: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_shield", "filled"));
pub const WindowText: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_text", "filled"));
pub const WindowWrench: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_wrench", "filled"));
pub const WorkIq: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "work_iq", "filled"));
pub const Wrench: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wrench", "filled"));
pub const WrenchScrewdriver: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wrench_screwdriver", "filled"));
pub const WrenchSettings: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wrench_settings", "filled"));
pub const XboxConsole: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "xbox_console", "filled"));
pub const XboxController: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "xbox_controller", "filled"));
pub const XboxControllerError: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "xbox_controller_error", "filled"));
pub const Xray: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "xray", "filled"));
pub const ZoomFit: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "zoom_fit", "filled"));
pub const ZoomIn: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "zoom_in", "filled"));
pub const ZoomOut: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "zoom_out", "filled"));
pub const AccessTime2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "access_time", "regular"));
pub const Accessibility2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "accessibility", "regular"));
pub const AccessibilityCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "accessibility_checkmark", "regular"));
pub const AccessibilityError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "accessibility_error", "regular"));
pub const AccessibilityMore2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "accessibility_more", "regular"));
pub const AccessibilityQuestionMark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "accessibility_question_mark", "regular"));
pub const Add2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "add", "regular"));
pub const AddCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "add_circle", "regular"));
pub const AddSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "add_square", "regular"));
pub const AddSquareMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "add_square_multiple", "regular"));
pub const AddStarburst2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "add_starburst", "regular"));
pub const AddSubtractCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "add_subtract_circle", "regular"));
pub const Agents2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "agents", "regular"));
pub const AgentsAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "agents_add", "regular"));
pub const AgentsPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "agents_person", "regular"));
pub const AgentsSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "agents_sync", "regular"));
pub const Airplane2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "airplane", "regular"));
pub const AirplaneLanding2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "airplane_landing", "regular"));
pub const AirplaneTakeOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "airplane_take_off", "regular"));
pub const Album2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "album", "regular"));
pub const AlbumAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "album_add", "regular"));
pub const AlbumSubtract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "album_subtract", "regular"));
pub const Alert2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "alert", "regular"));
pub const AlertBadge2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "alert_badge", "regular"));
pub const AlertOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "alert_off", "regular"));
pub const AlertOn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "alert_on", "regular"));
pub const AlertSnooze2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "alert_snooze", "regular"));
pub const AlertUrgent2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "alert_urgent", "regular"));
pub const AlignBottom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_bottom", "regular"));
pub const AlignCenterHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_center_horizontal", "regular"));
pub const AlignCenterVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_center_vertical", "regular"));
pub const AlignLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_left", "regular"));
pub const AlignRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_right", "regular"));
pub const AlignSpaceEvenlyHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_space_evenly_horizontal", "regular"));
pub const AlignSpaceEvenlyVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_space_evenly_vertical", "regular"));
pub const AlignStraighten2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_straighten", "regular"));
pub const AlignTop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "align_top", "regular"));
pub const AnimalCat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "animal_cat", "regular"));
pub const AnimalDog2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "animal_dog", "regular"));
pub const AnimalPawPrint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "animal_paw_print", "regular"));
pub const AnimalRabbit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "animal_rabbit", "regular"));
pub const AnimalTurtle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "animal_turtle", "regular"));
pub const AppFolder2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "app_folder", "regular"));
pub const AppGeneric2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "app_generic", "regular"));
pub const AppRecent2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "app_recent", "regular"));
pub const AppStore2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "app_store", "regular"));
pub const AppTitle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "app_title", "regular"));
pub const ApprovalsApp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "approvals_app", "regular"));
pub const Apps2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "apps", "regular"));
pub const AppsAddIn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "apps_add_in", "regular"));
pub const AppsAddInOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "apps_add_in_off", "regular"));
pub const AppsList2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "apps_list", "regular"));
pub const AppsListDetail2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "apps_list_detail", "regular"));
pub const Archive2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "archive", "regular"));
pub const ArchiveArrowBack2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "archive_arrow_back", "regular"));
pub const ArchiveClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "archive_clock", "regular"));
pub const ArchiveMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "archive_multiple", "regular"));
pub const ArchiveSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "archive_settings", "regular"));
pub const ArrowAutofitContent2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_content", "regular"));
pub const ArrowAutofitDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_down", "regular"));
pub const ArrowAutofitHeight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_height", "regular"));
pub const ArrowAutofitHeightDotted2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_height_dotted", "regular"));
pub const ArrowAutofitHeightIn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_height_in", "regular"));
pub const ArrowAutofitUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_up", "regular"));
pub const ArrowAutofitWidth2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_width", "regular"));
pub const ArrowAutofitWidthDotted2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_autofit_width_dotted", "regular"));
pub const ArrowBetweenDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_between_down", "regular"));
pub const ArrowBidirectionalLeftRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_bidirectional_left_right", "regular"));
pub const ArrowBidirectionalUpDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_bidirectional_up_down", "regular"));
pub const ArrowBounce2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_bounce", "regular"));
pub const ArrowCircleDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_down", "regular"));
pub const ArrowCircleDownDouble2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_down_double", "regular"));
pub const ArrowCircleDownRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_down_right", "regular"));
pub const ArrowCircleDownSplit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_down_split", "regular"));
pub const ArrowCircleLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_left", "regular"));
pub const ArrowCircleRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_right", "regular"));
pub const ArrowCircleUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_up", "regular"));
pub const ArrowCircleUpLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_up_left", "regular"));
pub const ArrowCircleUpRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_up_right", "regular"));
pub const ArrowCircleUpSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_circle_up_sparkle", "regular"));
pub const ArrowClockwise2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_clockwise", "regular"));
pub const ArrowClockwiseDashes2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_clockwise_dashes", "regular"));
pub const ArrowClockwiseDashesSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_clockwise_dashes_settings", "regular"));
pub const ArrowCollapseAll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_collapse_all", "regular"));
pub const ArrowCounterclockwise2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_counterclockwise", "regular"));
pub const ArrowCounterclockwiseDashes2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_counterclockwise_dashes", "regular"));
pub const ArrowCounterclockwiseInfo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_counterclockwise_info", "regular"));
pub const ArrowCurveDownLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_curve_down_left", "regular"));
pub const ArrowDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_down", "regular"));
pub const ArrowDownExclamation2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_down_exclamation", "regular"));
pub const ArrowDownLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_down_left", "regular"));
pub const ArrowDownRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_down_right", "regular"));
pub const ArrowDownload2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_download", "regular"));
pub const ArrowDownloadOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_download_off", "regular"));
pub const ArrowEnterLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_enter_left", "regular"));
pub const ArrowEnterUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_enter_up", "regular"));
pub const ArrowExit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_exit", "regular"));
pub const ArrowExpand2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_expand", "regular"));
pub const ArrowExpandAll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_expand_all", "regular"));
pub const ArrowExport2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_export", "regular"));
pub const ArrowExportLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_export_ltr", "regular"));
pub const ArrowExportRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_export_rtl", "regular"));
pub const ArrowExportUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_export_up", "regular"));
pub const ArrowFit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_fit", "regular"));
pub const ArrowFitIn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_fit_in", "regular"));
pub const ArrowFlowDiagonalUpRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_flow_diagonal_up_right", "regular"));
pub const ArrowFlowSquareMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_flow_square_multiple", "regular"));
pub const ArrowFlowUpRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_flow_up_right", "regular"));
pub const ArrowFlowUpRightRectangleMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_flow_up_right_rectangle_multiple", "regular"));
pub const ArrowForward2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_forward", "regular"));
pub const ArrowForwardDownLightning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_forward_down_lightning", "regular"));
pub const ArrowForwardDownPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_forward_down_person", "regular"));
pub const ArrowHookDownLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_hook_down_left", "regular"));
pub const ArrowHookDownRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_hook_down_right", "regular"));
pub const ArrowHookUpLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_hook_up_left", "regular"));
pub const ArrowHookUpRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_hook_up_right", "regular"));
pub const ArrowImport2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_import", "regular"));
pub const ArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_left", "regular"));
pub const ArrowMaximize2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_maximize", "regular"));
pub const ArrowMaximizeTopLeftBottomRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_maximize_top_left_bottom_right", "regular"));
pub const ArrowMaximizeVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_maximize_vertical", "regular"));
pub const ArrowMinimize2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_minimize", "regular"));
pub const ArrowMinimizeTopLeftBottomRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_minimize_top_left_bottom_right", "regular"));
pub const ArrowMinimizeVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_minimize_vertical", "regular"));
pub const ArrowMove2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_move", "regular"));
pub const ArrowNext2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_next", "regular"));
pub const ArrowOutlineDownLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_outline_down_left", "regular"));
pub const ArrowOutlineUpRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_outline_up_right", "regular"));
pub const ArrowParagraph2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_paragraph", "regular"));
pub const ArrowPrevious2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_previous", "regular"));
pub const ArrowRedo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_redo", "regular"));
pub const ArrowRepeat12: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_repeat_1", "regular"));
pub const ArrowRepeatAll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_repeat_all", "regular"));
pub const ArrowRepeatAllOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_repeat_all_off", "regular"));
pub const ArrowReply2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_reply", "regular"));
pub const ArrowReplyAll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_reply_all", "regular"));
pub const ArrowReplyDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_reply_down", "regular"));
pub const ArrowReset2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_reset", "regular"));
pub const ArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_right", "regular"));
pub const ArrowRotateClockwise2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_rotate_clockwise", "regular"));
pub const ArrowRotateCounterclockwise2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_rotate_counterclockwise", "regular"));
pub const ArrowRouting2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_routing", "regular"));
pub const ArrowRoutingRectangleMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_routing_rectangle_multiple", "regular"));
pub const ArrowShuffle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_shuffle", "regular"));
pub const ArrowShuffleOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_shuffle_off", "regular"));
pub const ArrowSort2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sort", "regular"));
pub const ArrowSortDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sort_down", "regular"));
pub const ArrowSortDownLines2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sort_down_lines", "regular"));
pub const ArrowSortUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sort_up", "regular"));
pub const ArrowSortUpLines2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sort_up_lines", "regular"));
pub const ArrowSplit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_split", "regular"));
pub const ArrowSquareDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_square_down", "regular"));
pub const ArrowSquareUpRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_square_up_right", "regular"));
pub const ArrowStepIn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_step_in", "regular"));
pub const ArrowStepInDiagonalDownLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_step_in_diagonal_down_left", "regular"));
pub const ArrowStepInLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_step_in_left", "regular"));
pub const ArrowStepInRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_step_in_right", "regular"));
pub const ArrowStepOut2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_step_out", "regular"));
pub const ArrowSwap2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_swap", "regular"));
pub const ArrowSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sync", "regular"));
pub const ArrowSyncCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sync_checkmark", "regular"));
pub const ArrowSyncCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sync_circle", "regular"));
pub const ArrowSyncDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_sync_dismiss", "regular"));
pub const ArrowTrending2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending", "regular"));
pub const ArrowTrendingCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_checkmark", "regular"));
pub const ArrowTrendingDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_down", "regular"));
pub const ArrowTrendingLines2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_lines", "regular"));
pub const ArrowTrendingSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_settings", "regular"));
pub const ArrowTrendingSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_sparkle", "regular"));
pub const ArrowTrendingText2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_text", "regular"));
pub const ArrowTrendingWrench2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_trending_wrench", "regular"));
pub const ArrowTurnBidirectionalDownRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_turn_bidirectional_down_right", "regular"));
pub const ArrowTurnRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_turn_right", "regular"));
pub const ArrowUndo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_undo", "regular"));
pub const ArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_up", "regular"));
pub const ArrowUpExclamation2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_up_exclamation", "regular"));
pub const ArrowUpLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_up_left", "regular"));
pub const ArrowUpRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_up_right", "regular"));
pub const ArrowUpRightDashes2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_up_right_dashes", "regular"));
pub const ArrowUpSquareSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_up_square_settings", "regular"));
pub const ArrowUpload2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrow_upload", "regular"));
pub const ArrowsBidirectional2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "arrows_bidirectional", "regular"));
pub const Attach2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "attach", "regular"));
pub const AttachArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "attach_arrow_right", "regular"));
pub const AttachText2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "attach_text", "regular"));
pub const AutoFitHeight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "auto_fit_height", "regular"));
pub const AutoFitWidth2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "auto_fit_width", "regular"));
pub const Autocorrect2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "autocorrect", "regular"));
pub const Autopilot2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "autopilot", "regular"));
pub const AutopilotFace2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "autopilot_face", "regular"));
pub const Autosum2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "autosum", "regular"));
pub const Backpack2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "backpack", "regular"));
pub const BackpackAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "backpack_add", "regular"));
pub const Backspace2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "backspace", "regular"));
pub const Badge2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "badge", "regular"));
pub const Balloon2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "balloon", "regular"));
pub const BarcodeScanner2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "barcode_scanner", "regular"));
pub const BarcodeScannerAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "barcode_scanner_add", "regular"));
pub const BarcodeScannerDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "barcode_scanner_dismiss", "regular"));
pub const Battery02: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_0", "regular"));
pub const Battery12: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_1", "regular"));
pub const Battery102: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_10", "regular"));
pub const Battery22: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_2", "regular"));
pub const Battery32: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_3", "regular"));
pub const Battery42: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_4", "regular"));
pub const Battery52: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_5", "regular"));
pub const Battery62: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_6", "regular"));
pub const Battery72: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_7", "regular"));
pub const Battery82: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_8", "regular"));
pub const Battery92: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_9", "regular"));
pub const BatteryCharge2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_charge", "regular"));
pub const BatteryCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_checkmark", "regular"));
pub const BatterySaver2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_saver", "regular"));
pub const BatteryWarning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "battery_warning", "regular"));
pub const Beach2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "beach", "regular"));
pub const Beaker2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "beaker", "regular"));
pub const BeakerAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "beaker_add", "regular"));
pub const BeakerDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "beaker_dismiss", "regular"));
pub const BeakerEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "beaker_edit", "regular"));
pub const Bed2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bed", "regular"));
pub const Bench2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bench", "regular"));
pub const BinFull2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bin_full", "regular"));
pub const BinRecycle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bin_recycle", "regular"));
pub const BinRecycleFull2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bin_recycle_full", "regular"));
pub const BinderTriangle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "binder_triangle", "regular"));
pub const Bluetooth2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bluetooth", "regular"));
pub const BluetoothConnected2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bluetooth_connected", "regular"));
pub const BluetoothDisabled2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bluetooth_disabled", "regular"));
pub const BluetoothSearching2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bluetooth_searching", "regular"));
pub const Blur2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "blur", "regular"));
pub const Board2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "board", "regular"));
pub const BoardHeart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "board_heart", "regular"));
pub const BoardSplit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "board_split", "regular"));
pub const Book2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book", "regular"));
pub const BookAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_add", "regular"));
pub const BookArrowClockwise2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_arrow_clockwise", "regular"));
pub const BookClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_clock", "regular"));
pub const BookCoins2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_coins", "regular"));
pub const BookCompass2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_compass", "regular"));
pub const BookContacts2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_contacts", "regular"));
pub const BookDatabase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_database", "regular"));
pub const BookExclamationMark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_exclamation_mark", "regular"));
pub const BookGlobe2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_globe", "regular"));
pub const BookInformation2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_information", "regular"));
pub const BookLetter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_letter", "regular"));
pub const BookNumber2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_number", "regular"));
pub const BookOpen2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_open", "regular"));
pub const BookOpenGlobe2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_open_globe", "regular"));
pub const BookOpenLightbulb2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_open_lightbulb", "regular"));
pub const BookOpenMicrophone2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_open_microphone", "regular"));
pub const BookPulse2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_pulse", "regular"));
pub const BookQuestionMark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_question_mark", "regular"));
pub const BookQuestionMarkRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_question_mark_rtl", "regular"));
pub const BookSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_search", "regular"));
pub const BookStar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_star", "regular"));
pub const BookTheta2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_theta", "regular"));
pub const BookToolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "book_toolbox", "regular"));
pub const Bookmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bookmark", "regular"));
pub const BookmarkAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bookmark_add", "regular"));
pub const BookmarkMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bookmark_multiple", "regular"));
pub const BookmarkOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bookmark_off", "regular"));
pub const BookmarkSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bookmark_search", "regular"));
pub const BorderAll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_all", "regular"));
pub const BorderBottom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_bottom", "regular"));
pub const BorderBottomDouble2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_bottom_double", "regular"));
pub const BorderBottomThick2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_bottom_thick", "regular"));
pub const BorderInside2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_inside", "regular"));
pub const BorderLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_left", "regular"));
pub const BorderLeftRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_left_right", "regular"));
pub const BorderNone2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_none", "regular"));
pub const BorderOutside2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_outside", "regular"));
pub const BorderOutsideThick2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_outside_thick", "regular"));
pub const BorderRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_right", "regular"));
pub const BorderTop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_top", "regular"));
pub const BorderTopBottom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_top_bottom", "regular"));
pub const BorderTopBottomDouble2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_top_bottom_double", "regular"));
pub const BorderTopBottomThick2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "border_top_bottom_thick", "regular"));
pub const Bot2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bot", "regular"));
pub const BotAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bot_add", "regular"));
pub const BotSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bot_sparkle", "regular"));
pub const BowTie2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bow_tie", "regular"));
pub const BowlChopsticks2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bowl_chopsticks", "regular"));
pub const BowlSalad2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bowl_salad", "regular"));
pub const Box2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box", "regular"));
pub const BoxArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_arrow_left", "regular"));
pub const BoxArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_arrow_up", "regular"));
pub const BoxCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_checkmark", "regular"));
pub const BoxDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_dismiss", "regular"));
pub const BoxEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_edit", "regular"));
pub const BoxMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_multiple", "regular"));
pub const BoxMultipleArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_multiple_arrow_left", "regular"));
pub const BoxMultipleArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_multiple_arrow_right", "regular"));
pub const BoxMultipleCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_multiple_checkmark", "regular"));
pub const BoxMultipleSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_multiple_search", "regular"));
pub const BoxSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_search", "regular"));
pub const BoxToolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "box_toolbox", "regular"));
pub const Braces2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "braces", "regular"));
pub const BracesVariable2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "braces_variable", "regular"));
pub const Brain2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "brain", "regular"));
pub const BrainCircuit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "brain_circuit", "regular"));
pub const BrainSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "brain_sparkle", "regular"));
pub const Branch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "branch", "regular"));
pub const BranchCompare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "branch_compare", "regular"));
pub const BranchFork2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "branch_fork", "regular"));
pub const BranchForkHint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "branch_fork_hint", "regular"));
pub const BranchForkLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "branch_fork_link", "regular"));
pub const BreakoutRoom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "breakout_room", "regular"));
pub const Briefcase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "briefcase", "regular"));
pub const BriefcaseMedical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "briefcase_medical", "regular"));
pub const BriefcaseOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "briefcase_off", "regular"));
pub const BriefcasePerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "briefcase_person", "regular"));
pub const BriefcaseSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "briefcase_search", "regular"));
pub const BrightnessHigh2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "brightness_high", "regular"));
pub const BrightnessLow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "brightness_low", "regular"));
pub const BroadActivityFeed2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "broad_activity_feed", "regular"));
pub const Broom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "broom", "regular"));
pub const Bug2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "bug", "regular"));
pub const Building2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building", "regular"));
pub const BuildingBank2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_bank", "regular"));
pub const BuildingBankLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_bank_link", "regular"));
pub const BuildingBankToolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_bank_toolbox", "regular"));
pub const BuildingCloud2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_cloud", "regular"));
pub const BuildingDesktop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_desktop", "regular"));
pub const BuildingFactory2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_factory", "regular"));
pub const BuildingGovernment2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_government", "regular"));
pub const BuildingGovernmentSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_government_search", "regular"));
pub const BuildingHome2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_home", "regular"));
pub const BuildingLighthouse2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_lighthouse", "regular"));
pub const BuildingMosque2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_mosque", "regular"));
pub const BuildingMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_multiple", "regular"));
pub const BuildingPeople2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_people", "regular"));
pub const BuildingRetail2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_retail", "regular"));
pub const BuildingRetailMoney2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_retail_money", "regular"));
pub const BuildingRetailMore2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_retail_more", "regular"));
pub const BuildingRetailShield2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_retail_shield", "regular"));
pub const BuildingRetailToolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_retail_toolbox", "regular"));
pub const BuildingShop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_shop", "regular"));
pub const BuildingSkyscraper2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_skyscraper", "regular"));
pub const BuildingSwap2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_swap", "regular"));
pub const BuildingTownhouse2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "building_townhouse", "regular"));
pub const Calculator2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calculator", "regular"));
pub const CalculatorArrowClockwise2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calculator_arrow_clockwise", "regular"));
pub const CalculatorMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calculator_multiple", "regular"));
pub const Calendar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar", "regular"));
pub const Calendar3Day2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_3_day", "regular"));
pub const CalendarAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_add", "regular"));
pub const CalendarAgenda2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_agenda", "regular"));
pub const CalendarAgendaClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_agenda_clock", "regular"));
pub const CalendarArrowCounterclockwise2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_arrow_counterclockwise", "regular"));
pub const CalendarArrowDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_arrow_down", "regular"));
pub const CalendarArrowRepeatAll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_arrow_repeat_all", "regular"));
pub const CalendarArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_arrow_right", "regular"));
pub const CalendarAssistant2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_assistant", "regular"));
pub const CalendarCancel2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_cancel", "regular"));
pub const CalendarChat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_chat", "regular"));
pub const CalendarCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_checkmark", "regular"));
pub const CalendarCheckmarkCenter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_checkmark_center", "regular"));
pub const CalendarCheckmarkSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_checkmark_sparkle", "regular"));
pub const CalendarClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_clock", "regular"));
pub const CalendarDataBar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_data_bar", "regular"));
pub const CalendarDate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_date", "regular"));
pub const CalendarDay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_day", "regular"));
pub const CalendarEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_edit", "regular"));
pub const CalendarEmpty2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_empty", "regular"));
pub const CalendarError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_error", "regular"));
pub const CalendarEye2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_eye", "regular"));
pub const CalendarLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_link", "regular"));
pub const CalendarLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_lock", "regular"));
pub const CalendarLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_ltr", "regular"));
pub const CalendarMonth2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_month", "regular"));
pub const CalendarMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_multiple", "regular"));
pub const CalendarNote2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_note", "regular"));
pub const CalendarPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_person", "regular"));
pub const CalendarPlay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_play", "regular"));
pub const CalendarQuestionMark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_question_mark", "regular"));
pub const CalendarRecord2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_record", "regular"));
pub const CalendarReply2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_reply", "regular"));
pub const CalendarRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_rtl", "regular"));
pub const CalendarSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_settings", "regular"));
pub const CalendarShield2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_shield", "regular"));
pub const CalendarSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_sparkle", "regular"));
pub const CalendarStar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_star", "regular"));
pub const CalendarSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_sync", "regular"));
pub const CalendarTemplate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_template", "regular"));
pub const CalendarToday2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_today", "regular"));
pub const CalendarToolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_toolbox", "regular"));
pub const CalendarVideo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_video", "regular"));
pub const CalendarWeekNumbers2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_week_numbers", "regular"));
pub const CalendarWeekStart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_week_start", "regular"));
pub const CalendarWorkWeek2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calendar_work_week", "regular"));
pub const Call2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call", "regular"));
pub const CallAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_add", "regular"));
pub const CallCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_checkmark", "regular"));
pub const CallChevronDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_chevron_down", "regular"));
pub const CallDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_dismiss", "regular"));
pub const CallEnd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_end", "regular"));
pub const CallForward2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_forward", "regular"));
pub const CallInbound2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_inbound", "regular"));
pub const CallMissed2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_missed", "regular"));
pub const CallOutbound2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_outbound", "regular"));
pub const CallPark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_park", "regular"));
pub const CallPause2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_pause", "regular"));
pub const CallProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_prohibited", "regular"));
pub const CallRectangleLandscape2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_rectangle_landscape", "regular"));
pub const CallSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_square", "regular"));
pub const CallTransfer2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_transfer", "regular"));
pub const CallWarning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "call_warning", "regular"));
pub const CalligraphyPen2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "calligraphy_pen", "regular"));
pub const Camera2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera", "regular"));
pub const CameraAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera_add", "regular"));
pub const CameraArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera_arrow_up", "regular"));
pub const CameraDome2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera_dome", "regular"));
pub const CameraOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera_off", "regular"));
pub const CameraSparkles2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera_sparkles", "regular"));
pub const CameraSwitch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "camera_switch", "regular"));
pub const CardUi2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "card_ui", "regular"));
pub const CardUiInfo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "card_ui_info", "regular"));
pub const CardUiPortraitFlip2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "card_ui_portrait_flip", "regular"));
pub const CaretDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "caret_down", "regular"));
pub const CaretDownRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "caret_down_right", "regular"));
pub const CaretLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "caret_left", "regular"));
pub const CaretRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "caret_right", "regular"));
pub const CaretUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "caret_up", "regular"));
pub const Cart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cart", "regular"));
pub const Cast2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cast", "regular"));
pub const CastMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cast_multiple", "regular"));
pub const CatchUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "catch_up", "regular"));
pub const Cellular3g2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_3g", "regular"));
pub const Cellular4g2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_4g", "regular"));
pub const Cellular5g2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_5g", "regular"));
pub const CellularData12: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_data_1", "regular"));
pub const CellularData22: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_data_2", "regular"));
pub const CellularData32: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_data_3", "regular"));
pub const CellularData42: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_data_4", "regular"));
pub const CellularData52: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_data_5", "regular"));
pub const CellularOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_off", "regular"));
pub const CellularWarning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cellular_warning", "regular"));
pub const CenterHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "center_horizontal", "regular"));
pub const CenterVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "center_vertical", "regular"));
pub const Certificate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "certificate", "regular"));
pub const CertificateOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "certificate_off", "regular"));
pub const Channel2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel", "regular"));
pub const ChannelAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_add", "regular"));
pub const ChannelAlert2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_alert", "regular"));
pub const ChannelArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_arrow_left", "regular"));
pub const ChannelArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_arrow_right", "regular"));
pub const ChannelDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_dismiss", "regular"));
pub const ChannelShare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_share", "regular"));
pub const ChannelSubtract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "channel_subtract", "regular"));
pub const ChartMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chart_multiple", "regular"));
pub const ChartPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chart_person", "regular"));
pub const Chat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat", "regular"));
pub const ChatAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_add", "regular"));
pub const ChatArrowBackDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_arrow_back_down", "regular"));
pub const ChatBubblesQuestion2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_bubbles_question", "regular"));
pub const ChatCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_checkmark", "regular"));
pub const ChatCursor2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_cursor", "regular"));
pub const ChatDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_dismiss", "regular"));
pub const ChatEmpty2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_empty", "regular"));
pub const ChatHelp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_help", "regular"));
pub const ChatHintHalf2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_hint_half", "regular"));
pub const ChatHistory2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_history", "regular"));
pub const ChatLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_lock", "regular"));
pub const ChatMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_multiple", "regular"));
pub const ChatMultipleCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_multiple_checkmark", "regular"));
pub const ChatMultipleHeart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_multiple_heart", "regular"));
pub const ChatMultipleMinus2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_multiple_minus", "regular"));
pub const ChatMultiplePerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_multiple_person", "regular"));
pub const ChatOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_off", "regular"));
pub const ChatSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_settings", "regular"));
pub const ChatSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_sparkle", "regular"));
pub const ChatVideo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_video", "regular"));
pub const ChatWarning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chat_warning", "regular"));
pub const Check2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "check", "regular"));
pub const Checkbox12: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_1", "regular"));
pub const Checkbox22: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_2", "regular"));
pub const CheckboxArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_arrow_right", "regular"));
pub const CheckboxChecked2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_checked", "regular"));
pub const CheckboxIndeterminate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_indeterminate", "regular"));
pub const CheckboxPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_person", "regular"));
pub const CheckboxUnchecked2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_unchecked", "regular"));
pub const CheckboxWarning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkbox_warning", "regular"));
pub const Checkmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark", "regular"));
pub const CheckmarkCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_circle", "regular"));
pub const CheckmarkCircleHint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_circle_hint", "regular"));
pub const CheckmarkCircleSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_circle_sparkle", "regular"));
pub const CheckmarkCircleSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_circle_square", "regular"));
pub const CheckmarkCircleWarning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_circle_warning", "regular"));
pub const CheckmarkLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_lock", "regular"));
pub const CheckmarkSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_square", "regular"));
pub const CheckmarkStarburst2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_starburst", "regular"));
pub const CheckmarkUnderlineCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "checkmark_underline_circle", "regular"));
pub const Chess2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chess", "regular"));
pub const ChevronCircleDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_circle_down", "regular"));
pub const ChevronCircleLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_circle_left", "regular"));
pub const ChevronCircleRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_circle_right", "regular"));
pub const ChevronCircleUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_circle_up", "regular"));
pub const ChevronDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_down", "regular"));
pub const ChevronDownUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_down_up", "regular"));
pub const ChevronLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_left", "regular"));
pub const ChevronRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_right", "regular"));
pub const ChevronUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_up", "regular"));
pub const ChevronUpDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "chevron_up_down", "regular"));
pub const Circle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle", "regular"));
pub const CircleEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_edit", "regular"));
pub const CircleHalfFill2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_half_fill", "regular"));
pub const CircleHighlight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_highlight", "regular"));
pub const CircleHint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_hint", "regular"));
pub const CircleHintCursor2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_hint_cursor", "regular"));
pub const CircleHintDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_hint_dismiss", "regular"));
pub const CircleHintHalfVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_hint_half_vertical", "regular"));
pub const CircleImage2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_image", "regular"));
pub const CircleLine2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_line", "regular"));
pub const CircleMultipleConcentric2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_multiple_concentric", "regular"));
pub const CircleMultipleConcentricDashes2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_multiple_concentric_dashes", "regular"));
pub const CircleMultipleHintCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_multiple_hint_checkmark", "regular"));
pub const CircleOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_off", "regular"));
pub const CircleShadow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_shadow", "regular"));
pub const CircleSmall2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_small", "regular"));
pub const CircleSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "circle_sparkle", "regular"));
pub const City2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "city", "regular"));
pub const Class2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "class", "regular"));
pub const Classification2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "classification", "regular"));
pub const ClearFormatting2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clear_formatting", "regular"));
pub const Clipboard2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard", "regular"));
pub const Clipboard3Day2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_3_day", "regular"));
pub const ClipboardArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_arrow_right", "regular"));
pub const ClipboardBrush2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_brush", "regular"));
pub const ClipboardChatEmpty2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_chat_empty", "regular"));
pub const ClipboardCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_checkmark", "regular"));
pub const ClipboardClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_clock", "regular"));
pub const ClipboardCode2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_code", "regular"));
pub const ClipboardDataBar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_data_bar", "regular"));
pub const ClipboardDay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_day", "regular"));
pub const ClipboardError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_error", "regular"));
pub const ClipboardHeart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_heart", "regular"));
pub const ClipboardImage2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_image", "regular"));
pub const ClipboardLetter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_letter", "regular"));
pub const ClipboardLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_link", "regular"));
pub const ClipboardMarkdown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_markdown", "regular"));
pub const ClipboardMathFormula2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_math_formula", "regular"));
pub const ClipboardMonth2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_month", "regular"));
pub const ClipboardMore2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_more", "regular"));
pub const ClipboardNumber1232: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_number_123", "regular"));
pub const ClipboardOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_off", "regular"));
pub const ClipboardPaste2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_paste", "regular"));
pub const ClipboardPulse2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_pulse", "regular"));
pub const ClipboardSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_search", "regular"));
pub const ClipboardSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_settings", "regular"));
pub const ClipboardTask2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_task", "regular"));
pub const ClipboardTaskAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_task_add", "regular"));
pub const ClipboardTaskListLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_task_list_ltr", "regular"));
pub const ClipboardTaskListRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_task_list_rtl", "regular"));
pub const ClipboardTextEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_text_edit", "regular"));
pub const ClipboardTextLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_text_ltr", "regular"));
pub const ClipboardTextRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clipboard_text_rtl", "regular"));
pub const Clock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock", "regular"));
pub const ClockAlarm2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_alarm", "regular"));
pub const ClockArrowDownload2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_arrow_download", "regular"));
pub const ClockBill2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_bill", "regular"));
pub const ClockDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_dismiss", "regular"));
pub const ClockLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_lock", "regular"));
pub const ClockPause2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_pause", "regular"));
pub const ClockSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_sparkle", "regular"));
pub const ClockToolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_toolbox", "regular"));
pub const ClockWarning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clock_warning", "regular"));
pub const ClosedCaption2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "closed_caption", "regular"));
pub const ClosedCaptionOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "closed_caption_off", "regular"));
pub const ClothesHanger2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clothes_hanger", "regular"));
pub const Cloud2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud", "regular"));
pub const CloudAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_add", "regular"));
pub const CloudArchive2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_archive", "regular"));
pub const CloudArrowDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_arrow_down", "regular"));
pub const CloudArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_arrow_right", "regular"));
pub const CloudArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_arrow_up", "regular"));
pub const CloudBeaker2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_beaker", "regular"));
pub const CloudBidirectional2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_bidirectional", "regular"));
pub const CloudCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_checkmark", "regular"));
pub const CloudCube2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_cube", "regular"));
pub const CloudDesktop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_desktop", "regular"));
pub const CloudDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_dismiss", "regular"));
pub const CloudEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_edit", "regular"));
pub const CloudError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_error", "regular"));
pub const CloudFlow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_flow", "regular"));
pub const CloudLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_link", "regular"));
pub const CloudOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_off", "regular"));
pub const CloudSwap2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_swap", "regular"));
pub const CloudSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_sync", "regular"));
pub const CloudWords2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cloud_words", "regular"));
pub const Clover2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "clover", "regular"));
pub const Code2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "code", "regular"));
pub const CodeBlock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "code_block", "regular"));
pub const CodeBlockEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "code_block_edit", "regular"));
pub const CodeCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "code_circle", "regular"));
pub const CodeOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "code_off", "regular"));
pub const CoinMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "coin_multiple", "regular"));
pub const CoinStack2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "coin_stack", "regular"));
pub const Collections2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "collections", "regular"));
pub const CollectionsAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "collections_add", "regular"));
pub const CollectionsEmpty2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "collections_empty", "regular"));
pub const Color2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color", "regular"));
pub const ColorBackground2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color_background", "regular"));
pub const ColorBackgroundAccent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color_background_accent", "regular"));
pub const ColorFill2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color_fill", "regular"));
pub const ColorFillAccent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color_fill_accent", "regular"));
pub const ColorLine2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color_line", "regular"));
pub const ColorLineAccent: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color_line_accent", "regular"));
pub const ColorOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "color_off", "regular"));
pub const Column2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "column", "regular"));
pub const ColumnEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "column_edit", "regular"));
pub const ColumnTriple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "column_triple", "regular"));
pub const ColumnTripleEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "column_triple_edit", "regular"));
pub const Comma2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comma", "regular"));
pub const Comment2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment", "regular"));
pub const CommentAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_add", "regular"));
pub const CommentArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_arrow_left", "regular"));
pub const CommentArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_arrow_right", "regular"));
pub const CommentBadge2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_badge", "regular"));
pub const CommentCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_checkmark", "regular"));
pub const CommentDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_dismiss", "regular"));
pub const CommentEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_edit", "regular"));
pub const CommentError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_error", "regular"));
pub const CommentLightning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_lightning", "regular"));
pub const CommentLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_link", "regular"));
pub const CommentMention2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_mention", "regular"));
pub const CommentMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_multiple", "regular"));
pub const CommentMultipleCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_multiple_checkmark", "regular"));
pub const CommentMultipleLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_multiple_link", "regular"));
pub const CommentNote2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_note", "regular"));
pub const CommentOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_off", "regular"));
pub const CommentQuote2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_quote", "regular"));
pub const CommentText2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "comment_text", "regular"));
pub const Communication2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "communication", "regular"));
pub const CommunicationPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "communication_person", "regular"));
pub const CommunicationShield2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "communication_shield", "regular"));
pub const CompassNorthwest2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "compass_northwest", "regular"));
pub const CompassTrueNorth2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "compass_true_north", "regular"));
pub const Component2DoubleTapSwipeDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "component_2_double_tap_swipe_down", "regular"));
pub const Component2DoubleTapSwipeUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "component_2_double_tap_swipe_up", "regular"));
pub const Compose2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "compose", "regular"));
pub const ConferenceRoom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "conference_room", "regular"));
pub const ConferenceRoomSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "conference_room_sparkle", "regular"));
pub const Connected2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "connected", "regular"));
pub const Connector2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "connector", "regular"));
pub const ContactCard2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "contact_card", "regular"));
pub const ContactCardGeneric2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "contact_card_generic", "regular"));
pub const ContactCardGroup2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "contact_card_group", "regular"));
pub const ContactCardRibbon2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "contact_card_ribbon", "regular"));
pub const ContentSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "content_settings", "regular"));
pub const ContentView2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "content_view", "regular"));
pub const ContentViewGallery2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "content_view_gallery", "regular"));
pub const ContentViewGalleryLightning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "content_view_gallery_lightning", "regular"));
pub const ContractDownLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "contract_down_left", "regular"));
pub const ContractUpRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "contract_up_right", "regular"));
pub const ControlButton2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "control_button", "regular"));
pub const ConvertRange2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "convert_range", "regular"));
pub const Cookies2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cookies", "regular"));
pub const Copy2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "copy", "regular"));
pub const CopyAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "copy_add", "regular"));
pub const CopyArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "copy_arrow_right", "regular"));
pub const CopySelect2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "copy_select", "regular"));
pub const Couch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "couch", "regular"));
pub const Counter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "counter", "regular"));
pub const Cowork2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cowork", "regular"));
pub const CreditCardClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "credit_card_clock", "regular"));
pub const CreditCardPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "credit_card_person", "regular"));
pub const CreditCardToolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "credit_card_toolbox", "regular"));
pub const Crop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crop", "regular"));
pub const CropArrowRotate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crop_arrow_rotate", "regular"));
pub const CropInterim2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crop_interim", "regular"));
pub const CropInterimOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crop_interim_off", "regular"));
pub const CropSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crop_sparkle", "regular"));
pub const Crown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crown", "regular"));
pub const CrownSubtract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "crown_subtract", "regular"));
pub const Cube2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cube", "regular"));
pub const CubeCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cube_checkmark", "regular"));
pub const CubeMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cube_multiple", "regular"));
pub const CubeQuick2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cube_quick", "regular"));
pub const CubeSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cube_sync", "regular"));
pub const CubeTree2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cube_tree", "regular"));
pub const CurrencyDollarEuro2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "currency_dollar_euro", "regular"));
pub const CurrencyDollarRupee2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "currency_dollar_rupee", "regular"));
pub const Cursor2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cursor", "regular"));
pub const CursorClick2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cursor_click", "regular"));
pub const CursorHover2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cursor_hover", "regular"));
pub const CursorHoverOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cursor_hover_off", "regular"));
pub const Cut2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "cut", "regular"));
pub const DarkTheme2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dark_theme", "regular"));
pub const DataArea2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_area", "regular"));
pub const DataBarHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_horizontal", "regular"));
pub const DataBarVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_vertical", "regular"));
pub const DataBarVerticalAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_vertical_add", "regular"));
pub const DataBarVerticalArrowDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_vertical_arrow_down", "regular"));
pub const DataBarVerticalAscending2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_vertical_ascending", "regular"));
pub const DataBarVerticalEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_vertical_edit", "regular"));
pub const DataBarVerticalStar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_bar_vertical_star", "regular"));
pub const DataFunnel2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_funnel", "regular"));
pub const DataHistogram2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_histogram", "regular"));
pub const DataLine2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_line", "regular"));
pub const DataPie2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_pie", "regular"));
pub const DataScatter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_scatter", "regular"));
pub const DataSunburst2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_sunburst", "regular"));
pub const DataTreemap2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_treemap", "regular"));
pub const DataTrending2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_trending", "regular"));
pub const DataUsage2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_usage", "regular"));
pub const DataUsageCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_usage_checkmark", "regular"));
pub const DataUsageEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_usage_edit", "regular"));
pub const DataUsageSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_usage_settings", "regular"));
pub const DataUsageSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_usage_sparkle", "regular"));
pub const DataUsageToolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_usage_toolbox", "regular"));
pub const DataWaterfall2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_waterfall", "regular"));
pub const DataWhisker2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "data_whisker", "regular"));
pub const Database2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database", "regular"));
pub const DatabaseArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_arrow_right", "regular"));
pub const DatabaseCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_checkmark", "regular"));
pub const DatabaseLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_link", "regular"));
pub const DatabasePerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_person", "regular"));
pub const DatabaseSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_search", "regular"));
pub const DatabaseSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_settings", "regular"));
pub const DatabaseSwitch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "database_switch", "regular"));
pub const DecimalArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "decimal_arrow_left", "regular"));
pub const DecimalArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "decimal_arrow_right", "regular"));
pub const Delete2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "delete", "regular"));
pub const DeleteDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "delete_dismiss", "regular"));
pub const DeleteOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "delete_off", "regular"));
pub const Dentist2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dentist", "regular"));
pub const DesignIdeas2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "design_ideas", "regular"));
pub const Desk2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desk", "regular"));
pub const DeskCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desk_checkmark", "regular"));
pub const DeskMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desk_multiple", "regular"));
pub const DeskMultipleCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desk_multiple_checkmark", "regular"));
pub const DeskSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desk_sparkle", "regular"));
pub const Desktop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop", "regular"));
pub const DesktopArrowDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_arrow_down", "regular"));
pub const DesktopArrowDownOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_arrow_down_off", "regular"));
pub const DesktopArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_arrow_right", "regular"));
pub const DesktopCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_checkmark", "regular"));
pub const DesktopCursor2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_cursor", "regular"));
pub const DesktopEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_edit", "regular"));
pub const DesktopFlow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_flow", "regular"));
pub const DesktopKeyboard2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_keyboard", "regular"));
pub const DesktopMac2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_mac", "regular"));
pub const DesktopOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_off", "regular"));
pub const DesktopPulse2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_pulse", "regular"));
pub const DesktopSignal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_signal", "regular"));
pub const DesktopSpeaker2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_speaker", "regular"));
pub const DesktopSpeakerOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_speaker_off", "regular"));
pub const DesktopSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_sync", "regular"));
pub const DesktopToolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_toolbox", "regular"));
pub const DesktopTower2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "desktop_tower", "regular"));
pub const DeveloperBoard2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "developer_board", "regular"));
pub const DeveloperBoardSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "developer_board_search", "regular"));
pub const DeviceEq2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "device_eq", "regular"));
pub const DeviceMeetingRoom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "device_meeting_room", "regular"));
pub const DeviceMeetingRoomAllInOne2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "device_meeting_room_all_in_one", "regular"));
pub const DeviceMeetingRoomBar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "device_meeting_room_bar", "regular"));
pub const DeviceMeetingRoomRemote2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "device_meeting_room_remote", "regular"));
pub const Diagram2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "diagram", "regular"));
pub const Dialpad2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dialpad", "regular"));
pub const DialpadOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dialpad_off", "regular"));
pub const DialpadQuestionMark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dialpad_question_mark", "regular"));
pub const Diamond2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "diamond", "regular"));
pub const DiamondDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "diamond_dismiss", "regular"));
pub const DiamondLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "diamond_link", "regular"));
pub const Directions2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "directions", "regular"));
pub const Dishwasher2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dishwasher", "regular"));
pub const Dismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dismiss", "regular"));
pub const DismissCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dismiss_circle", "regular"));
pub const DismissSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dismiss_square", "regular"));
pub const Diversity2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "diversity", "regular"));
pub const DividerShort2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "divider_short", "regular"));
pub const DividerTall2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "divider_tall", "regular"));
pub const Dock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dock", "regular"));
pub const DockRow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dock_row", "regular"));
pub const Doctor2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "doctor", "regular"));
pub const Document2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document", "regular"));
pub const Document1002: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_100", "regular"));
pub const DocumentAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_add", "regular"));
pub const DocumentArrowDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_arrow_down", "regular"));
pub const DocumentArrowDownOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_arrow_down_off", "regular"));
pub const DocumentArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_arrow_left", "regular"));
pub const DocumentArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_arrow_right", "regular"));
pub const DocumentArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_arrow_up", "regular"));
pub const DocumentBorder2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_border", "regular"));
pub const DocumentBorderPrint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_border_print", "regular"));
pub const DocumentBriefcase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_briefcase", "regular"));
pub const DocumentBulletList2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_bullet_list", "regular"));
pub const DocumentBulletListArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_bullet_list_arrow_left", "regular"));
pub const DocumentBulletListClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_bullet_list_clock", "regular"));
pub const DocumentBulletListCube2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_bullet_list_cube", "regular"));
pub const DocumentBulletListMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_bullet_list_multiple", "regular"));
pub const DocumentBulletListOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_bullet_list_off", "regular"));
pub const DocumentCatchUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_catch_up", "regular"));
pub const DocumentCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_checkmark", "regular"));
pub const DocumentChevronDouble2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_chevron_double", "regular"));
pub const DocumentCopy2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_copy", "regular"));
pub const DocumentCss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_css", "regular"));
pub const DocumentCsv2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_csv", "regular"));
pub const DocumentCube2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_cube", "regular"));
pub const DocumentData2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_data", "regular"));
pub const DocumentDataLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_data_link", "regular"));
pub const DocumentDataLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_data_lock", "regular"));
pub const DocumentDatabase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_database", "regular"));
pub const DocumentDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_dismiss", "regular"));
pub const DocumentEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_edit", "regular"));
pub const DocumentEndnote2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_endnote", "regular"));
pub const DocumentError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_error", "regular"));
pub const DocumentFit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_fit", "regular"));
pub const DocumentFlowchart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_flowchart", "regular"));
pub const DocumentFolder2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_folder", "regular"));
pub const DocumentFooter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_footer", "regular"));
pub const DocumentFooterDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_footer_dismiss", "regular"));
pub const DocumentGlobe2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_globe", "regular"));
pub const DocumentHeader2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_header", "regular"));
pub const DocumentHeaderArrowDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_header_arrow_down", "regular"));
pub const DocumentHeaderDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_header_dismiss", "regular"));
pub const DocumentHeaderFooter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_header_footer", "regular"));
pub const DocumentHeart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_heart", "regular"));
pub const DocumentHeartPulse2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_heart_pulse", "regular"));
pub const DocumentJavascript2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_javascript", "regular"));
pub const DocumentLandscape2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_landscape", "regular"));
pub const DocumentLandscapeData2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_landscape_data", "regular"));
pub const DocumentLandscapeSplit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_landscape_split", "regular"));
pub const DocumentLandscapeSplitHint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_landscape_split_hint", "regular"));
pub const DocumentLightning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_lightning", "regular"));
pub const DocumentLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_link", "regular"));
pub const DocumentLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_lock", "regular"));
pub const DocumentMargins2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_margins", "regular"));
pub const DocumentMention2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_mention", "regular"));
pub const DocumentMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_multiple", "regular"));
pub const DocumentMultiplePercent2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_multiple_percent", "regular"));
pub const DocumentMultipleProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_multiple_prohibited", "regular"));
pub const DocumentOnePage2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page", "regular"));
pub const DocumentOnePageAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page_add", "regular"));
pub const DocumentOnePageColumns2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page_columns", "regular"));
pub const DocumentOnePageLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page_link", "regular"));
pub const DocumentOnePageMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page_multiple", "regular"));
pub const DocumentOnePageMultipleSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page_multiple_sparkle", "regular"));
pub const DocumentOnePageSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_one_page_sparkle", "regular"));
pub const DocumentPageBottomCenter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_bottom_center", "regular"));
pub const DocumentPageBottomLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_bottom_left", "regular"));
pub const DocumentPageBottomRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_bottom_right", "regular"));
pub const DocumentPageBreak2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_break", "regular"));
pub const DocumentPageNumber2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_number", "regular"));
pub const DocumentPageTopCenter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_top_center", "regular"));
pub const DocumentPageTopLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_top_left", "regular"));
pub const DocumentPageTopRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_page_top_right", "regular"));
pub const DocumentPdf2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_pdf", "regular"));
pub const DocumentPercent2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_percent", "regular"));
pub const DocumentPill2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_pill", "regular"));
pub const DocumentPrint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_print", "regular"));
pub const DocumentProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_prohibited", "regular"));
pub const DocumentQuestionMark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_question_mark", "regular"));
pub const DocumentQueue2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_queue", "regular"));
pub const DocumentQueueAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_queue_add", "regular"));
pub const DocumentQueueMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_queue_multiple", "regular"));
pub const DocumentRibbon2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_ribbon", "regular"));
pub const DocumentSave2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_save", "regular"));
pub const DocumentSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_search", "regular"));
pub const DocumentSignature2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_signature", "regular"));
pub const DocumentSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_sparkle", "regular"));
pub const DocumentSplitHint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_split_hint", "regular"));
pub const DocumentSplitHintOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_split_hint_off", "regular"));
pub const DocumentSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_square", "regular"));
pub const DocumentSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_sync", "regular"));
pub const DocumentTable2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_table", "regular"));
pub const DocumentTableArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_table_arrow_right", "regular"));
pub const DocumentTableCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_table_checkmark", "regular"));
pub const DocumentTableCube2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_table_cube", "regular"));
pub const DocumentTableSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_table_search", "regular"));
pub const DocumentTableTruck2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_table_truck", "regular"));
pub const DocumentTarget2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_target", "regular"));
pub const DocumentText2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_text", "regular"));
pub const DocumentTextClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_text_clock", "regular"));
pub const DocumentTextExtract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_text_extract", "regular"));
pub const DocumentTextLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_text_link", "regular"));
pub const DocumentTextToolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_text_toolbox", "regular"));
pub const DocumentToolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_toolbox", "regular"));
pub const DocumentWidth2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_width", "regular"));
pub const DocumentWord2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "document_word", "regular"));
pub const Door2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "door", "regular"));
pub const DoorAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "door_add", "regular"));
pub const DoorArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "door_arrow_left", "regular"));
pub const DoorTag2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "door_tag", "regular"));
pub const DoubleSwipeDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "double_swipe_down", "regular"));
pub const DoubleSwipeUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "double_swipe_up", "regular"));
pub const DoubleTapSwipeDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "double_tap_swipe_down", "regular"));
pub const DoubleTapSwipeUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "double_tap_swipe_up", "regular"));
pub const Drafts2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drafts", "regular"));
pub const Drag2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drag", "regular"));
pub const DrawImage2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "draw_image", "regular"));
pub const DrawShape2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "draw_shape", "regular"));
pub const DrawText2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "draw_text", "regular"));
pub const Drawer2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drawer", "regular"));
pub const DrawerAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drawer_add", "regular"));
pub const DrawerArrowDownload2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drawer_arrow_download", "regular"));
pub const DrawerDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drawer_dismiss", "regular"));
pub const DrawerPlay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drawer_play", "regular"));
pub const DrawerSubtract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drawer_subtract", "regular"));
pub const DrinkBeer2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drink_beer", "regular"));
pub const DrinkCoffee2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drink_coffee", "regular"));
pub const DrinkMargarita2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drink_margarita", "regular"));
pub const DrinkToGo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drink_to_go", "regular"));
pub const DrinkWine2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drink_wine", "regular"));
pub const DriveTrain2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drive_train", "regular"));
pub const Drop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "drop", "regular"));
pub const DualScreen2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen", "regular"));
pub const DualScreenAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_add", "regular"));
pub const DualScreenArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_arrow_right", "regular"));
pub const DualScreenArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_arrow_up", "regular"));
pub const DualScreenClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_clock", "regular"));
pub const DualScreenClosedAlert2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_closed_alert", "regular"));
pub const DualScreenDesktop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_desktop", "regular"));
pub const DualScreenDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_dismiss", "regular"));
pub const DualScreenGroup2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_group", "regular"));
pub const DualScreenHeader2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_header", "regular"));
pub const DualScreenLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_lock", "regular"));
pub const DualScreenMirror2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_mirror", "regular"));
pub const DualScreenPagination2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_pagination", "regular"));
pub const DualScreenSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_settings", "regular"));
pub const DualScreenSpan2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_span", "regular"));
pub const DualScreenSpeaker2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_speaker", "regular"));
pub const DualScreenStatusBar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_status_bar", "regular"));
pub const DualScreenTablet2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_tablet", "regular"));
pub const DualScreenUpdate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_update", "regular"));
pub const DualScreenVerticalScroll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_vertical_scroll", "regular"));
pub const DualScreenVibrate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dual_screen_vibrate", "regular"));
pub const Dumbbell2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dumbbell", "regular"));
pub const Dust2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "dust", "regular"));
pub const Earth2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "earth", "regular"));
pub const EarthLeaf2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "earth_leaf", "regular"));
pub const Edit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit", "regular"));
pub const EditArrowBack2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_arrow_back", "regular"));
pub const EditLineHorizontal32: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_line_horizontal_3", "regular"));
pub const EditLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_lock", "regular"));
pub const EditOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_off", "regular"));
pub const EditPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_person", "regular"));
pub const EditProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_prohibited", "regular"));
pub const EditSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "edit_settings", "regular"));
pub const Elevator2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "elevator", "regular"));
pub const Emoji2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji", "regular"));
pub const EmojiAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_add", "regular"));
pub const EmojiAngry2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_angry", "regular"));
pub const EmojiEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_edit", "regular"));
pub const EmojiHand2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_hand", "regular"));
pub const EmojiHint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_hint", "regular"));
pub const EmojiLaugh2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_laugh", "regular"));
pub const EmojiMeh2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_meh", "regular"));
pub const EmojiMeme2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_meme", "regular"));
pub const EmojiMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_multiple", "regular"));
pub const EmojiSad2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_sad", "regular"));
pub const EmojiSadSlight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_sad_slight", "regular"));
pub const EmojiSmileSlight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_smile_slight", "regular"));
pub const EmojiSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_sparkle", "regular"));
pub const EmojiSurprise2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "emoji_surprise", "regular"));
pub const Engine2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "engine", "regular"));
pub const EqualCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "equal_circle", "regular"));
pub const EqualOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "equal_off", "regular"));
pub const Eraser2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eraser", "regular"));
pub const EraserMedium2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eraser_medium", "regular"));
pub const EraserSegment2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eraser_segment", "regular"));
pub const EraserSmall2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eraser_small", "regular"));
pub const EraserTool2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eraser_tool", "regular"));
pub const ErrorCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "error_circle", "regular"));
pub const ErrorCircleHint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "error_circle_hint", "regular"));
pub const ExpandUpLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "expand_up_left", "regular"));
pub const ExpandUpRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "expand_up_right", "regular"));
pub const ExtendedDock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "extended_dock", "regular"));
pub const Eye2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eye", "regular"));
pub const EyeCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eye_circle", "regular"));
pub const EyeLines2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eye_lines", "regular"));
pub const EyeOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eye_off", "regular"));
pub const EyeTracking2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eye_tracking", "regular"));
pub const EyeTrackingOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eye_tracking_off", "regular"));
pub const Eyedropper2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eyedropper", "regular"));
pub const EyedropperOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "eyedropper_off", "regular"));
pub const FStop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "f_stop", "regular"));
pub const FastAcceleration2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fast_acceleration", "regular"));
pub const FastForward2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fast_forward", "regular"));
pub const Feed2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "feed", "regular"));
pub const Filmstrip2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filmstrip", "regular"));
pub const FilmstripArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filmstrip_arrow_up", "regular"));
pub const FilmstripGlobe2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filmstrip_globe", "regular"));
pub const FilmstripImage2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filmstrip_image", "regular"));
pub const FilmstripPlay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filmstrip_play", "regular"));
pub const FilmstripSplit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filmstrip_split", "regular"));
pub const Filter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filter", "regular"));
pub const FilterAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filter_add", "regular"));
pub const FilterDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filter_dismiss", "regular"));
pub const FilterSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "filter_sync", "regular"));
pub const Fingerprint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fingerprint", "regular"));
pub const Fire2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fire", "regular"));
pub const Fireplace2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fireplace", "regular"));
pub const FixedWidth2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fixed_width", "regular"));
pub const Flag2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flag", "regular"));
pub const FlagClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flag_clock", "regular"));
pub const FlagOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flag_off", "regular"));
pub const Flash2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash", "regular"));
pub const FlashAuto2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash_auto", "regular"));
pub const FlashCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash_checkmark", "regular"));
pub const FlashFlow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash_flow", "regular"));
pub const FlashOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash_off", "regular"));
pub const FlashSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash_settings", "regular"));
pub const FlashSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flash_sparkle", "regular"));
pub const Flashlight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flashlight", "regular"));
pub const FlashlightOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flashlight_off", "regular"));
pub const FlipHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flip_horizontal", "regular"));
pub const FlipVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flip_vertical", "regular"));
pub const Flow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flow", "regular"));
pub const FlowArrow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flow_arrow", "regular"));
pub const FlowDot2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flow_dot", "regular"));
pub const FlowSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flow_sparkle", "regular"));
pub const Flowchart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flowchart", "regular"));
pub const FlowchartCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "flowchart_circle", "regular"));
pub const Fluent2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fluent", "regular"));
pub const Fluid2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fluid", "regular"));
pub const Folder2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder", "regular"));
pub const FolderAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_add", "regular"));
pub const FolderArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_arrow_left", "regular"));
pub const FolderArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_arrow_right", "regular"));
pub const FolderArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_arrow_up", "regular"));
pub const FolderDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_dismiss", "regular"));
pub const FolderDocument2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_document", "regular"));
pub const FolderGlobe2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_globe", "regular"));
pub const FolderLightning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_lightning", "regular"));
pub const FolderLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_link", "regular"));
pub const FolderMail2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_mail", "regular"));
pub const FolderMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_multiple", "regular"));
pub const FolderOpen2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_open", "regular"));
pub const FolderOpenDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_open_down", "regular"));
pub const FolderOpenVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_open_vertical", "regular"));
pub const FolderPeople2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_people", "regular"));
pub const FolderPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_person", "regular"));
pub const FolderProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_prohibited", "regular"));
pub const FolderSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_search", "regular"));
pub const FolderSwap2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_swap", "regular"));
pub const FolderSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_sync", "regular"));
pub const FolderZip2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "folder_zip", "regular"));
pub const FontDecrease2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "font_decrease", "regular"));
pub const FontIncrease2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "font_increase", "regular"));
pub const FontSpaceTrackingIn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "font_space_tracking_in", "regular"));
pub const FontSpaceTrackingOut2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "font_space_tracking_out", "regular"));
pub const Food2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food", "regular"));
pub const FoodApple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_apple", "regular"));
pub const FoodCake2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_cake", "regular"));
pub const FoodCarrot2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_carrot", "regular"));
pub const FoodChickenLeg2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_chicken_leg", "regular"));
pub const FoodEgg2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_egg", "regular"));
pub const FoodFish2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_fish", "regular"));
pub const FoodGrains2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_grains", "regular"));
pub const FoodPizza2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_pizza", "regular"));
pub const FoodToast2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "food_toast", "regular"));
pub const Form2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "form", "regular"));
pub const FormMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "form_multiple", "regular"));
pub const FormMultipleCollection2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "form_multiple_collection", "regular"));
pub const FormNew2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "form_new", "regular"));
pub const Fps1202: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fps_120", "regular"));
pub const Fps2402: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fps_240", "regular"));
pub const Fps302: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fps_30", "regular"));
pub const Fps602: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fps_60", "regular"));
pub const Fps9602: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "fps_960", "regular"));
pub const Frame2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "frame", "regular"));
pub const FullScreenMaximize2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "full_screen_maximize", "regular"));
pub const FullScreenMinimize2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "full_screen_minimize", "regular"));
pub const Games2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "games", "regular"));
pub const GanttChart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gantt_chart", "regular"));
pub const Gas2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gas", "regular"));
pub const GasPump2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gas_pump", "regular"));
pub const Gauge2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gauge", "regular"));
pub const GaugeRotate02: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gauge_rotate_0", "regular"));
pub const GaugeRotate3152: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gauge_rotate_315", "regular"));
pub const Gavel2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gavel", "regular"));
pub const Gesture2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gesture", "regular"));
pub const Gif2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gif", "regular"));
pub const Gift2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift", "regular"));
pub const GiftCard2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift_card", "regular"));
pub const GiftCardAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift_card_add", "regular"));
pub const GiftCardArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift_card_arrow_right", "regular"));
pub const GiftCardMoney2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift_card_money", "regular"));
pub const GiftCardMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift_card_multiple", "regular"));
pub const GiftOpen2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "gift_open", "regular"));
pub const Glance2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "glance", "regular"));
pub const GlanceHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "glance_horizontal", "regular"));
pub const GlanceHorizontalSparkles2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "glance_horizontal_sparkles", "regular"));
pub const Glasses2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "glasses", "regular"));
pub const GlassesOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "glasses_off", "regular"));
pub const Globe2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe", "regular"));
pub const GlobeAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_add", "regular"));
pub const GlobeArrowForward2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_arrow_forward", "regular"));
pub const GlobeArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_arrow_up", "regular"));
pub const GlobeClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_clock", "regular"));
pub const GlobeDesktop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_desktop", "regular"));
pub const GlobeError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_error", "regular"));
pub const GlobeLocation2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_location", "regular"));
pub const GlobeOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_off", "regular"));
pub const GlobePerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_person", "regular"));
pub const GlobeProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_prohibited", "regular"));
pub const GlobeSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_search", "regular"));
pub const GlobeShield2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_shield", "regular"));
pub const GlobeSurface2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_surface", "regular"));
pub const GlobeSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_sync", "regular"));
pub const GlobeVideo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_video", "regular"));
pub const GlobeWarning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "globe_warning", "regular"));
pub const Grid2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "grid", "regular"));
pub const GridCircles2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "grid_circles", "regular"));
pub const GridDots2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "grid_dots", "regular"));
pub const Group2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "group", "regular"));
pub const GroupDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "group_dismiss", "regular"));
pub const GroupList2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "group_list", "regular"));
pub const GroupReturn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "group_return", "regular"));
pub const Guardian2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "guardian", "regular"));
pub const Guest2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "guest", "regular"));
pub const GuestAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "guest_add", "regular"));
pub const Guitar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "guitar", "regular"));
pub const HandDraw2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_draw", "regular"));
pub const HandLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_left", "regular"));
pub const HandLeftChat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_left_chat", "regular"));
pub const HandMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_multiple", "regular"));
pub const HandMultipleStack2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_multiple_stack", "regular"));
pub const HandPoint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_point", "regular"));
pub const HandRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_right", "regular"));
pub const HandRightOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_right_off", "regular"));
pub const HandWave2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hand_wave", "regular"));
pub const Handshake2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "handshake", "regular"));
pub const HapticStrong2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "haptic_strong", "regular"));
pub const HapticWeak2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "haptic_weak", "regular"));
pub const HardDrive2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hard_drive", "regular"));
pub const HardDriveCall2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hard_drive_call", "regular"));
pub const HatGraduation2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hat_graduation", "regular"));
pub const HatGraduationAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hat_graduation_add", "regular"));
pub const HatGraduationSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hat_graduation_sparkle", "regular"));
pub const Hd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hd", "regular"));
pub const HdOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hd_off", "regular"));
pub const Hdr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hdr", "regular"));
pub const HdrOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hdr_off", "regular"));
pub const Headphones2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "headphones", "regular"));
pub const HeadphonesSoundWave2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "headphones_sound_wave", "regular"));
pub const Headset2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "headset", "regular"));
pub const HeadsetAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "headset_add", "regular"));
pub const HeadsetVr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "headset_vr", "regular"));
pub const HeadsetVrOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "headset_vr_off", "regular"));
pub const Heart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "heart", "regular"));
pub const HeartBroken2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "heart_broken", "regular"));
pub const HeartCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "heart_circle", "regular"));
pub const HeartCircleHint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "heart_circle_hint", "regular"));
pub const HeartOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "heart_off", "regular"));
pub const HeartPulse2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "heart_pulse", "regular"));
pub const Hexagon2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hexagon", "regular"));
pub const HexagonSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hexagon_sparkle", "regular"));
pub const HexagonThree2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hexagon_three", "regular"));
pub const Highlight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "highlight", "regular"));
pub const Highway2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "highway", "regular"));
pub const History2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "history", "regular"));
pub const HistoryDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "history_dismiss", "regular"));
pub const Home2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home", "regular"));
pub const HomeAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_add", "regular"));
pub const HomeCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_checkmark", "regular"));
pub const HomeDatabase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_database", "regular"));
pub const HomeEmpty2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_empty", "regular"));
pub const HomeGarage2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_garage", "regular"));
pub const HomeHeart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_heart", "regular"));
pub const HomeMoney2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_money", "regular"));
pub const HomeMore2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_more", "regular"));
pub const HomePerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_person", "regular"));
pub const HomeSplit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "home_split", "regular"));
pub const Hourglass2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hourglass", "regular"));
pub const HourglassHalf2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hourglass_half", "regular"));
pub const HourglassOneQuarter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hourglass_one_quarter", "regular"));
pub const HourglassThreeQuarter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "hourglass_three_quarter", "regular"));
pub const Icons2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "icons", "regular"));
pub const Image2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image", "regular"));
pub const ImageAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_add", "regular"));
pub const ImageAltText2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_alt_text", "regular"));
pub const ImageArrowBack2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_arrow_back", "regular"));
pub const ImageArrowCounterclockwise2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_arrow_counterclockwise", "regular"));
pub const ImageArrowForward2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_arrow_forward", "regular"));
pub const ImageBorder2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_border", "regular"));
pub const ImageCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_circle", "regular"));
pub const ImageCopy2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_copy", "regular"));
pub const ImageEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_edit", "regular"));
pub const ImageGlobe2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_globe", "regular"));
pub const ImageMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_multiple", "regular"));
pub const ImageOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_off", "regular"));
pub const ImageProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_prohibited", "regular"));
pub const ImageReflection2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_reflection", "regular"));
pub const ImageSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_search", "regular"));
pub const ImageShadow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_shadow", "regular"));
pub const ImageSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_sparkle", "regular"));
pub const ImageSplit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_split", "regular"));
pub const ImageTable2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "image_table", "regular"));
pub const ImmersiveReader2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "immersive_reader", "regular"));
pub const Important2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "important", "regular"));
pub const Incognito2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "incognito", "regular"));
pub const Info2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "info", "regular"));
pub const InfoSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "info_sparkle", "regular"));
pub const InkStroke2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ink_stroke", "regular"));
pub const InkStrokeArrowDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ink_stroke_arrow_down", "regular"));
pub const InkStrokeArrowUpDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ink_stroke_arrow_up_down", "regular"));
pub const InkingTool2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "inking_tool", "regular"));
pub const InprivateAccount2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "inprivate_account", "regular"));
pub const IosArrow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ios_arrow", "regular"));
pub const IosArrowLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ios_arrow_ltr", "regular"));
pub const IosArrowRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ios_arrow_rtl", "regular"));
pub const Iot2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "iot", "regular"));
pub const IotAlert2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "iot_alert", "regular"));
pub const ItemCompare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "item_compare", "regular"));
pub const Javascript2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "javascript", "regular"));
pub const Key2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "key", "regular"));
pub const KeyCommand2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "key_command", "regular"));
pub const KeyMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "key_multiple", "regular"));
pub const KeyReset2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "key_reset", "regular"));
pub const Keyboard2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard", "regular"));
pub const Keyboard1232: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_123", "regular"));
pub const KeyboardDock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_dock", "regular"));
pub const KeyboardLayoutFloat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_layout_float", "regular"));
pub const KeyboardLayoutOneHandedLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_layout_one_handed_left", "regular"));
pub const KeyboardLayoutResize2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_layout_resize", "regular"));
pub const KeyboardLayoutSplit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_layout_split", "regular"));
pub const KeyboardOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_off", "regular"));
pub const KeyboardShift2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_shift", "regular"));
pub const KeyboardShiftUppercase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_shift_uppercase", "regular"));
pub const KeyboardTab2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "keyboard_tab", "regular"));
pub const Kiosk2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "kiosk", "regular"));
pub const Laptop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "laptop", "regular"));
pub const LaptopBriefcase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "laptop_briefcase", "regular"));
pub const LaptopMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "laptop_multiple", "regular"));
pub const LaptopOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "laptop_off", "regular"));
pub const LaptopPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "laptop_person", "regular"));
pub const LaptopSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "laptop_settings", "regular"));
pub const Lasso2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lasso", "regular"));
pub const LauncherSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "launcher_settings", "regular"));
pub const Layer2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layer", "regular"));
pub const LayerDiagonal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layer_diagonal", "regular"));
pub const LayerDiagonalAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layer_diagonal_add", "regular"));
pub const LayerDiagonalPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layer_diagonal_person", "regular"));
pub const LayerDiagonalSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layer_diagonal_sparkle", "regular"));
pub const LayoutAddAbove2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_add_above", "regular"));
pub const LayoutAddBelow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_add_below", "regular"));
pub const LayoutCellFour2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_cell_four", "regular"));
pub const LayoutColumnFour2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_four", "regular"));
pub const LayoutColumnOneThirdLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_one_third_left", "regular"));
pub const LayoutColumnOneThirdRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_one_third_right", "regular"));
pub const LayoutColumnOneThirdRightHint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_one_third_right_hint", "regular"));
pub const LayoutColumnThree2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_three", "regular"));
pub const LayoutColumnTwo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two", "regular"));
pub const LayoutColumnTwoEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_edit", "regular"));
pub const LayoutColumnTwoSplitLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_split_left", "regular"));
pub const LayoutColumnTwoSplitRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_column_two_split_right", "regular"));
pub const LayoutDynamic2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_dynamic", "regular"));
pub const LayoutInfographic2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_infographic", "regular"));
pub const LayoutRowFour2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_four", "regular"));
pub const LayoutRowThree2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_three", "regular"));
pub const LayoutRowTwo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two", "regular"));
pub const LayoutRowTwoSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_settings", "regular"));
pub const LayoutRowTwoSplitBottom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_split_bottom", "regular"));
pub const LayoutRowTwoSplitTop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "layout_row_two_split_top", "regular"));
pub const LeafOne2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "leaf_one", "regular"));
pub const LeafThree2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "leaf_three", "regular"));
pub const LeafTwo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "leaf_two", "regular"));
pub const LearningApp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "learning_app", "regular"));
pub const Library2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "library", "regular"));
pub const Lightbulb2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb", "regular"));
pub const LightbulbCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb_checkmark", "regular"));
pub const LightbulbCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb_circle", "regular"));
pub const LightbulbFilament2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb_filament", "regular"));
pub const LightbulbPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb_person", "regular"));
pub const LightbulbPulse2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb_pulse", "regular"));
pub const LightbulbSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lightbulb_sparkle", "regular"));
pub const Likert2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "likert", "regular"));
pub const Line2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line", "regular"));
pub const LineDashes2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_dashes", "regular"));
pub const LineFlowDiagonalUpRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_flow_diagonal_up_right", "regular"));
pub const LineHorizontal12: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_horizontal_1", "regular"));
pub const LineHorizontal1Dashes2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_horizontal_1_dashes", "regular"));
pub const LineHorizontal2DashesSolid2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_horizontal_2_dashes_solid", "regular"));
pub const LineHorizontal32: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_horizontal_3", "regular"));
pub const LineHorizontal42: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_horizontal_4", "regular"));
pub const LineStyle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_style", "regular"));
pub const LineStyleSketch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_style_sketch", "regular"));
pub const LineThickness2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "line_thickness", "regular"));
pub const Link2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link", "regular"));
pub const LinkAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_add", "regular"));
pub const LinkDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_dismiss", "regular"));
pub const LinkEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_edit", "regular"));
pub const LinkMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_multiple", "regular"));
pub const LinkOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_off", "regular"));
pub const LinkPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_person", "regular"));
pub const LinkSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_settings", "regular"));
pub const LinkSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "link_square", "regular"));
pub const List2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "list", "regular"));
pub const ListBar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "list_bar", "regular"));
pub const Live2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "live", "regular"));
pub const LiveOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "live_off", "regular"));
pub const LocalLanguage2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "local_language", "regular"));
pub const Location2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location", "regular"));
pub const LocationAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_add", "regular"));
pub const LocationArrow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_arrow", "regular"));
pub const LocationCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_checkmark", "regular"));
pub const LocationDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_dismiss", "regular"));
pub const LocationLive2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_live", "regular"));
pub const LocationOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_off", "regular"));
pub const LocationRipple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_ripple", "regular"));
pub const LocationSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_settings", "regular"));
pub const LocationTargetSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "location_target_square", "regular"));
pub const LockClosed2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lock_closed", "regular"));
pub const LockClosedKey2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lock_closed_key", "regular"));
pub const LockClosedRibbon2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lock_closed_ribbon", "regular"));
pub const LockMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lock_multiple", "regular"));
pub const LockOpen2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lock_open", "regular"));
pub const LockShield2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lock_shield", "regular"));
pub const Lottery2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "lottery", "regular"));
pub const Luggage2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "luggage", "regular"));
pub const Mail2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail", "regular"));
pub const MailAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_add", "regular"));
pub const MailAlert2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_alert", "regular"));
pub const MailAllRead2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_all_read", "regular"));
pub const MailArrowClockwise2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_arrow_clockwise", "regular"));
pub const MailArrowDoubleBack2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_arrow_double_back", "regular"));
pub const MailArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_arrow_up", "regular"));
pub const MailAttach2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_attach", "regular"));
pub const MailCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_checkmark", "regular"));
pub const MailClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_clock", "regular"));
pub const MailCopy2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_copy", "regular"));
pub const MailDataBar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_data_bar", "regular"));
pub const MailDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_dismiss", "regular"));
pub const MailEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_edit", "regular"));
pub const MailError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_error", "regular"));
pub const MailFishHook2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_fish_hook", "regular"));
pub const MailInbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox", "regular"));
pub const MailInboxAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox_add", "regular"));
pub const MailInboxAll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox_all", "regular"));
pub const MailInboxArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox_arrow_right", "regular"));
pub const MailInboxArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox_arrow_up", "regular"));
pub const MailInboxCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox_checkmark", "regular"));
pub const MailInboxDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_inbox_dismiss", "regular"));
pub const MailLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_link", "regular"));
pub const MailList2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_list", "regular"));
pub const MailMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_multiple", "regular"));
pub const MailOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_off", "regular"));
pub const MailOpenPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_open_person", "regular"));
pub const MailProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_prohibited", "regular"));
pub const MailRead2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_read", "regular"));
pub const MailReadBriefcase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_read_briefcase", "regular"));
pub const MailReadMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_read_multiple", "regular"));
pub const MailRewind2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_rewind", "regular"));
pub const MailTemplate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_template", "regular"));
pub const MailUnread2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_unread", "regular"));
pub const MailWarning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mail_warning", "regular"));
pub const Map2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "map", "regular"));
pub const MapDrive2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "map_drive", "regular"));
pub const Markdown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "markdown", "regular"));
pub const MatchAppLayout2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "match_app_layout", "regular"));
pub const MathFormatLinear2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "math_format_linear", "regular"));
pub const MathFormatProfessional2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "math_format_professional", "regular"));
pub const MathFormula2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "math_formula", "regular"));
pub const MathSymbols2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "math_symbols", "regular"));
pub const Maximize2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "maximize", "regular"));
pub const Medal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "medal", "regular"));
pub const MeetNow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "meet_now", "regular"));
pub const Megaphone2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "megaphone", "regular"));
pub const MegaphoneCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "megaphone_circle", "regular"));
pub const MegaphoneLoud2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "megaphone_loud", "regular"));
pub const MegaphoneOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "megaphone_off", "regular"));
pub const Mention2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mention", "regular"));
pub const Merge2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "merge", "regular"));
pub const Mic2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic", "regular"));
pub const MicLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_link", "regular"));
pub const MicOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_off", "regular"));
pub const MicProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_prohibited", "regular"));
pub const MicPulse2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_pulse", "regular"));
pub const MicPulseOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_pulse_off", "regular"));
pub const MicRecord2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_record", "regular"));
pub const MicSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_settings", "regular"));
pub const MicSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_sparkle", "regular"));
pub const MicSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mic_sync", "regular"));
pub const MicrophoneChat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "microphone_chat", "regular"));
pub const Microscope2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "microscope", "regular"));
pub const Midi2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "midi", "regular"));
pub const MidiOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "midi_off", "regular"));
pub const MobileOptimized2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mobile_optimized", "regular"));
pub const Mold2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mold", "regular"));
pub const Molecule2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "molecule", "regular"));
pub const Money2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "money", "regular"));
pub const MoneyCalculator2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "money_calculator", "regular"));
pub const MoneyDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "money_dismiss", "regular"));
pub const MoneyHand2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "money_hand", "regular"));
pub const MoneyOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "money_off", "regular"));
pub const MoneySettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "money_settings", "regular"));
pub const MoreCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "more_circle", "regular"));
pub const MoreHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "more_horizontal", "regular"));
pub const MoreVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "more_vertical", "regular"));
pub const MountainLocationBottom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mountain_location_bottom", "regular"));
pub const MountainLocationTop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mountain_location_top", "regular"));
pub const MountainTrail2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "mountain_trail", "regular"));
pub const MoviesAndTv2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "movies_and_tv", "regular"));
pub const Multiplier12x2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiplier_1_2x", "regular"));
pub const Multiplier15x2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiplier_1_5x", "regular"));
pub const Multiplier18x2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiplier_1_8x", "regular"));
pub const Multiplier1x2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiplier_1x", "regular"));
pub const Multiplier2x2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiplier_2x", "regular"));
pub const Multiplier5x2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiplier_5x", "regular"));
pub const MultiselectLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiselect_ltr", "regular"));
pub const MultiselectRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "multiselect_rtl", "regular"));
pub const MusicNote12: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "music_note_1", "regular"));
pub const MusicNote22: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "music_note_2", "regular"));
pub const MusicNoteOff12: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "music_note_off_1", "regular"));
pub const MusicNoteOff22: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "music_note_off_2", "regular"));
pub const MyLocation2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "my_location", "regular"));
pub const Navigation2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "navigation", "regular"));
pub const NavigationBriefcase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "navigation_briefcase", "regular"));
pub const NavigationPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "navigation_person", "regular"));
pub const NavigationUnread2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "navigation_unread", "regular"));
pub const NetworkCheck2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "network_check", "regular"));
pub const New2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "new", "regular"));
pub const News2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "news", "regular"));
pub const Next2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "next", "regular"));
pub const NextFrame2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "next_frame", "regular"));
pub const Note2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "note", "regular"));
pub const NoteAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "note_add", "regular"));
pub const NoteEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "note_edit", "regular"));
pub const Notebook2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook", "regular"));
pub const NotebookAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_add", "regular"));
pub const NotebookError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_error", "regular"));
pub const NotebookLightning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_lightning", "regular"));
pub const NotebookQuestionMark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_question_mark", "regular"));
pub const NotebookSection2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_section", "regular"));
pub const NotebookSectionArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_section_arrow_right", "regular"));
pub const NotebookSubsection2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_subsection", "regular"));
pub const NotebookSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notebook_sync", "regular"));
pub const Notepad2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notepad", "regular"));
pub const NotepadPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notepad_person", "regular"));
pub const NotepadPersonOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notepad_person_off", "regular"));
pub const NotepadSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "notepad_sparkle", "regular"));
pub const NumberCircle02: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_0", "regular"));
pub const NumberCircle12: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_1", "regular"));
pub const NumberCircle22: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_2", "regular"));
pub const NumberCircle32: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_3", "regular"));
pub const NumberCircle42: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_4", "regular"));
pub const NumberCircle52: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_5", "regular"));
pub const NumberCircle62: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_6", "regular"));
pub const NumberCircle72: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_7", "regular"));
pub const NumberCircle82: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_8", "regular"));
pub const NumberCircle92: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_circle_9", "regular"));
pub const NumberRow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_row", "regular"));
pub const NumberSymbol2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_symbol", "regular"));
pub const NumberSymbolDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_symbol_dismiss", "regular"));
pub const NumberSymbolSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "number_symbol_square", "regular"));
pub const Omega2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "omega", "regular"));
pub const Open2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "open", "regular"));
pub const OpenFolder2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "open_folder", "regular"));
pub const OpenOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "open_off", "regular"));
pub const Options2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "options", "regular"));
pub const OptionsSpeaker2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "options_speaker", "regular"));
pub const Organization2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "organization", "regular"));
pub const OrganizationAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "organization_add", "regular"));
pub const OrganizationHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "organization_horizontal", "regular"));
pub const Orientation2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "orientation", "regular"));
pub const OrientationPortrait2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "orientation_portrait", "regular"));
pub const Oval2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "oval", "regular"));
pub const Oven2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "oven", "regular"));
pub const PaddingDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "padding_down", "regular"));
pub const PaddingLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "padding_left", "regular"));
pub const PaddingRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "padding_right", "regular"));
pub const PaddingTop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "padding_top", "regular"));
pub const PageFit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "page_fit", "regular"));
pub const PaintBrush2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_brush", "regular"));
pub const PaintBrushArrowDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_brush_arrow_down", "regular"));
pub const PaintBrushArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_brush_arrow_up", "regular"));
pub const PaintBrushSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_brush_sparkle", "regular"));
pub const PaintBrushSubtract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_brush_subtract", "regular"));
pub const PaintBucket2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_bucket", "regular"));
pub const PaintBucketBrush2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "paint_bucket_brush", "regular"));
pub const Pair2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pair", "regular"));
pub const PanelLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left", "regular"));
pub const PanelLeftAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_add", "regular"));
pub const PanelLeftContract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_contract", "regular"));
pub const PanelLeftExpand2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_expand", "regular"));
pub const PanelLeftHeader2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_header", "regular"));
pub const PanelLeftHeaderAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_header_add", "regular"));
pub const PanelLeftHeaderKey2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_header_key", "regular"));
pub const PanelLeftKey2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_key", "regular"));
pub const PanelLeftText2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_text", "regular"));
pub const PanelLeftTextAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_text_add", "regular"));
pub const PanelLeftTextDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_left_text_dismiss", "regular"));
pub const PanelRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_right", "regular"));
pub const PanelRightContract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_right_contract", "regular"));
pub const PanelRightCursor2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_right_cursor", "regular"));
pub const PanelRightGallery2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_right_gallery", "regular"));
pub const PanelTopGallery2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "panel_top_gallery", "regular"));
pub const Password2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "password", "regular"));
pub const PasswordClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "password_clock", "regular"));
pub const Patch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "patch", "regular"));
pub const Patient2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "patient", "regular"));
pub const Pause2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pause", "regular"));
pub const PauseCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pause_circle", "regular"));
pub const Payment2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "payment", "regular"));
pub const PaymentWireless2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "payment_wireless", "regular"));
pub const Pen2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pen", "regular"));
pub const PenDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pen_dismiss", "regular"));
pub const PenOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pen_off", "regular"));
pub const PenProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pen_prohibited", "regular"));
pub const PenSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pen_sparkle", "regular"));
pub const PenSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pen_sync", "regular"));
pub const People2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people", "regular"));
pub const PeopleAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_add", "regular"));
pub const PeopleAudience2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_audience", "regular"));
pub const PeopleCall2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_call", "regular"));
pub const PeopleChat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_chat", "regular"));
pub const PeopleCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_checkmark", "regular"));
pub const PeopleCommunication2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_communication", "regular"));
pub const PeopleCommunity2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_community", "regular"));
pub const PeopleCommunityAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_community_add", "regular"));
pub const PeopleEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_edit", "regular"));
pub const PeopleError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_error", "regular"));
pub const PeopleInterwoven2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_interwoven", "regular"));
pub const PeopleLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_link", "regular"));
pub const PeopleList2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_list", "regular"));
pub const PeopleLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_lock", "regular"));
pub const PeopleMoney2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_money", "regular"));
pub const PeopleProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_prohibited", "regular"));
pub const PeopleQueue2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_queue", "regular"));
pub const PeopleSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_search", "regular"));
pub const PeopleSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_settings", "regular"));
pub const PeopleStar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_star", "regular"));
pub const PeopleSubtract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_subtract", "regular"));
pub const PeopleSwap2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_swap", "regular"));
pub const PeopleSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_sync", "regular"));
pub const PeopleTeam2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_team", "regular"));
pub const PeopleTeamAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_team_add", "regular"));
pub const PeopleTeamDelete2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_team_delete", "regular"));
pub const PeopleTeamToolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "people_team_toolbox", "regular"));
pub const Person2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person", "regular"));
pub const PersonAccounts2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_accounts", "regular"));
pub const PersonAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_add", "regular"));
pub const PersonAlert2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_alert", "regular"));
pub const PersonAlertOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_alert_off", "regular"));
pub const PersonArrowBack2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_arrow_back", "regular"));
pub const PersonArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_arrow_left", "regular"));
pub const PersonArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_arrow_right", "regular"));
pub const PersonAvailable2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_available", "regular"));
pub const PersonBoard2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_board", "regular"));
pub const PersonBoardAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_board_add", "regular"));
pub const PersonBriefcase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_briefcase", "regular"));
pub const PersonCall2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_call", "regular"));
pub const PersonChat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_chat", "regular"));
pub const PersonCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_circle", "regular"));
pub const PersonCircleOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_circle_off", "regular"));
pub const PersonClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_clock", "regular"));
pub const PersonDelete2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_delete", "regular"));
pub const PersonEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_edit", "regular"));
pub const PersonError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_error", "regular"));
pub const PersonFeedback2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_feedback", "regular"));
pub const PersonGuest2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_guest", "regular"));
pub const PersonHeadHint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_head_hint", "regular"));
pub const PersonHeart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_heart", "regular"));
pub const PersonHome2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_home", "regular"));
pub const PersonInfo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_info", "regular"));
pub const PersonKey2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_key", "regular"));
pub const PersonLightbulb2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_lightbulb", "regular"));
pub const PersonLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_link", "regular"));
pub const PersonLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_lock", "regular"));
pub const PersonMail2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_mail", "regular"));
pub const PersonMoney2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_money", "regular"));
pub const PersonNote2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_note", "regular"));
pub const PersonPasskey2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_passkey", "regular"));
pub const PersonPhone2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_phone", "regular"));
pub const PersonPill2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_pill", "regular"));
pub const PersonProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_prohibited", "regular"));
pub const PersonQuestionMark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_question_mark", "regular"));
pub const PersonRibbon2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_ribbon", "regular"));
pub const PersonSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_search", "regular"));
pub const PersonShield2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_shield", "regular"));
pub const PersonSoundSpatial2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_sound_spatial", "regular"));
pub const PersonSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_square", "regular"));
pub const PersonSquareAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_square_add", "regular"));
pub const PersonSquareCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_square_checkmark", "regular"));
pub const PersonStar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_star", "regular"));
pub const PersonStarburst2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_starburst", "regular"));
pub const PersonSubtract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_subtract", "regular"));
pub const PersonSupport2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_support", "regular"));
pub const PersonSwap2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_swap", "regular"));
pub const PersonSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_sync", "regular"));
pub const PersonTag2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_tag", "regular"));
pub const PersonTentative2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_tentative", "regular"));
pub const PersonVoice2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_voice", "regular"));
pub const PersonWalking2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_walking", "regular"));
pub const PersonWarning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "person_warning", "regular"));
pub const Phone2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone", "regular"));
pub const PhoneAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_add", "regular"));
pub const PhoneArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_arrow_right", "regular"));
pub const PhoneBriefcase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_briefcase", "regular"));
pub const PhoneChat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_chat", "regular"));
pub const PhoneCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_checkmark", "regular"));
pub const PhoneDesktop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_desktop", "regular"));
pub const PhoneDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_dismiss", "regular"));
pub const PhoneEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_edit", "regular"));
pub const PhoneFooterArrowDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_footer_arrow_down", "regular"));
pub const PhoneHeaderArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_header_arrow_up", "regular"));
pub const PhoneKey2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_key", "regular"));
pub const PhoneLaptop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_laptop", "regular"));
pub const PhoneLinkSetup2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_link_setup", "regular"));
pub const PhoneLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_lock", "regular"));
pub const PhoneMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_multiple", "regular"));
pub const PhoneMultipleSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_multiple_settings", "regular"));
pub const PhonePageHeader2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_page_header", "regular"));
pub const PhonePagination2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_pagination", "regular"));
pub const PhonePerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_person", "regular"));
pub const PhoneScreenTime2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_screen_time", "regular"));
pub const PhoneShake2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_shake", "regular"));
pub const PhoneSpanIn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_span_in", "regular"));
pub const PhoneSpanOut2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_span_out", "regular"));
pub const PhoneSpeaker2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_speaker", "regular"));
pub const PhoneStatusBar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_status_bar", "regular"));
pub const PhoneSubtract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_subtract", "regular"));
pub const PhoneTablet2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_tablet", "regular"));
pub const PhoneUpdate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_update", "regular"));
pub const PhoneUpdateCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_update_checkmark", "regular"));
pub const PhoneVerticalScroll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_vertical_scroll", "regular"));
pub const PhoneVibrate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "phone_vibrate", "regular"));
pub const PhotoFilter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "photo_filter", "regular"));
pub const Pi2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pi", "regular"));
pub const PictureInPicture2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "picture_in_picture", "regular"));
pub const PictureInPictureEnter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "picture_in_picture_enter", "regular"));
pub const PictureInPictureExit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "picture_in_picture_exit", "regular"));
pub const Pill2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pill", "regular"));
pub const Pin2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pin", "regular"));
pub const PinOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pin_off", "regular"));
pub const Pipeline2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pipeline", "regular"));
pub const Pivot2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pivot", "regular"));
pub const Planet2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "planet", "regular"));
pub const PlantCattail2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plant_cattail", "regular"));
pub const PlantGrass2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plant_grass", "regular"));
pub const PlantRagweed2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plant_ragweed", "regular"));
pub const Play2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "play", "regular"));
pub const PlayCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "play_circle", "regular"));
pub const PlayCircleHint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "play_circle_hint", "regular"));
pub const PlayCircleHintHalf2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "play_circle_hint_half", "regular"));
pub const PlayCircleSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "play_circle_sparkle", "regular"));
pub const PlugConnected2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plug_connected", "regular"));
pub const PlugConnectedSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plug_connected_settings", "regular"));
pub const PlugDisconnected2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plug_disconnected", "regular"));
pub const PlugPuzzle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "plug_puzzle", "regular"));
pub const PointScan2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "point_scan", "regular"));
pub const Poll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "poll", "regular"));
pub const PollHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "poll_horizontal", "regular"));
pub const PollOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "poll_off", "regular"));
pub const PortHdmi2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "port_hdmi", "regular"));
pub const PortMicroUsb2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "port_micro_usb", "regular"));
pub const PortUsbA2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "port_usb_a", "regular"));
pub const PortUsbC2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "port_usb_c", "regular"));
pub const PositionBackward2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "position_backward", "regular"));
pub const PositionForward2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "position_forward", "regular"));
pub const PositionToBack2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "position_to_back", "regular"));
pub const PositionToFront2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "position_to_front", "regular"));
pub const Power2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "power", "regular"));
pub const Predictions2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "predictions", "regular"));
pub const Premium2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "premium", "regular"));
pub const PremiumPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "premium_person", "regular"));
pub const PresenceAvailable2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presence_available", "regular"));
pub const PresenceAway2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presence_away", "regular"));
pub const PresenceBlocked: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presence_blocked", "regular"));
pub const PresenceDnd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presence_dnd", "regular"));
pub const PresenceOffline: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presence_offline", "regular"));
pub const PresenceOof: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presence_oof", "regular"));
pub const PresenceTentative: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presence_tentative", "regular"));
pub const PresenceUnknown: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presence_unknown", "regular"));
pub const Presenter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presenter", "regular"));
pub const PresenterOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "presenter_off", "regular"));
pub const PreviewLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "preview_link", "regular"));
pub const Previous2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "previous", "regular"));
pub const PreviousFrame2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "previous_frame", "regular"));
pub const Print2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "print", "regular"));
pub const PrintAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "print_add", "regular"));
pub const Production2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "production", "regular"));
pub const ProductionCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "production_checkmark", "regular"));
pub const Prohibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "prohibited", "regular"));
pub const ProhibitedMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "prohibited_multiple", "regular"));
pub const ProjectionScreen2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "projection_screen", "regular"));
pub const ProjectionScreenDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "projection_screen_dismiss", "regular"));
pub const ProjectionScreenText2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "projection_screen_text", "regular"));
pub const Prompt2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "prompt", "regular"));
pub const ProtocolHandler2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "protocol_handler", "regular"));
pub const Pulse2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pulse", "regular"));
pub const PulseSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "pulse_square", "regular"));
pub const PuzzleCube2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "puzzle_cube", "regular"));
pub const PuzzleCubePiece2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "puzzle_cube_piece", "regular"));
pub const PuzzlePiece2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "puzzle_piece", "regular"));
pub const QrCode2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "qr_code", "regular"));
pub const Question2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "question", "regular"));
pub const QuestionCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "question_circle", "regular"));
pub const Quiz2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "quiz", "regular"));
pub const QuizNew2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "quiz_new", "regular"));
pub const RadioButton2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "radio_button", "regular"));
pub const RatingMature2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rating_mature", "regular"));
pub const RatioOneToOne2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ratio_one_to_one", "regular"));
pub const ReOrder2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "re_order", "regular"));
pub const ReOrderDotsHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "re_order_dots_horizontal", "regular"));
pub const ReOrderDotsVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "re_order_dots_vertical", "regular"));
pub const ReOrderVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "re_order_vertical", "regular"));
pub const ReadAloud2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "read_aloud", "regular"));
pub const ReadingList2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "reading_list", "regular"));
pub const ReadingListAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "reading_list_add", "regular"));
pub const ReadingModeMobile2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "reading_mode_mobile", "regular"));
pub const RealEstate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "real_estate", "regular"));
pub const Receipt2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt", "regular"));
pub const ReceiptAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt_add", "regular"));
pub const ReceiptBag2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt_bag", "regular"));
pub const ReceiptCube2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt_cube", "regular"));
pub const ReceiptMoney2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt_money", "regular"));
pub const ReceiptPlay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt_play", "regular"));
pub const ReceiptSparkles2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "receipt_sparkles", "regular"));
pub const Record2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "record", "regular"));
pub const RecordStop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "record_stop", "regular"));
pub const RectangleLandscape2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rectangle_landscape", "regular"));
pub const RectangleLandscapeHintCopy2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rectangle_landscape_hint_copy", "regular"));
pub const RectangleLandscapeSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rectangle_landscape_sparkle", "regular"));
pub const RectangleLandscapeSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rectangle_landscape_sync", "regular"));
pub const RectangleLandscapeSyncOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rectangle_landscape_sync_off", "regular"));
pub const RectanglePortrait2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rectangle_portrait", "regular"));
pub const RemixAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "remix_add", "regular"));
pub const Rename2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rename", "regular"));
pub const RenameA2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rename_a", "regular"));
pub const Replay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "replay", "regular"));
pub const Resize2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "resize", "regular"));
pub const ResizeImage2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "resize_image", "regular"));
pub const ResizeLarge2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "resize_large", "regular"));
pub const ResizeSmall2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "resize_small", "regular"));
pub const ResizeTable2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "resize_table", "regular"));
pub const ResizeVideo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "resize_video", "regular"));
pub const Reward2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "reward", "regular"));
pub const Rewind2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rewind", "regular"));
pub const Rhombus2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rhombus", "regular"));
pub const Ribbon2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ribbon", "regular"));
pub const RibbonAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ribbon_add", "regular"));
pub const RibbonOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ribbon_off", "regular"));
pub const RibbonStar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ribbon_star", "regular"));
pub const Road2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "road", "regular"));
pub const RoadCone2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "road_cone", "regular"));
pub const Rocket2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rocket", "regular"));
pub const RotateLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rotate_left", "regular"));
pub const RotateRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rotate_right", "regular"));
pub const Router2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "router", "regular"));
pub const RouterOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "router_off", "regular"));
pub const RowChild2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "row_child", "regular"));
pub const RowTriple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "row_triple", "regular"));
pub const Rss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "rss", "regular"));
pub const Ruler2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ruler", "regular"));
pub const Run2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "run", "regular"));
pub const Sanitize2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sanitize", "regular"));
pub const Save2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "save", "regular"));
pub const SaveArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "save_arrow_right", "regular"));
pub const SaveCopy2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "save_copy", "regular"));
pub const SaveEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "save_edit", "regular"));
pub const SaveMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "save_multiple", "regular"));
pub const SaveSync2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "save_sync", "regular"));
pub const Savings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "savings", "regular"));
pub const ScaleFill2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scale_fill", "regular"));
pub const ScaleFit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scale_fit", "regular"));
pub const Scales2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scales", "regular"));
pub const Scan2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan", "regular"));
pub const ScanCamera2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_camera", "regular"));
pub const ScanDash2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_dash", "regular"));
pub const ScanObject2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_object", "regular"));
pub const ScanPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_person", "regular"));
pub const ScanQrCode2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_qr_code", "regular"));
pub const ScanTable2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_table", "regular"));
pub const ScanText2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_text", "regular"));
pub const ScanThumbUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_thumb_up", "regular"));
pub const ScanThumbUpOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_thumb_up_off", "regular"));
pub const ScanType2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_type", "regular"));
pub const ScanTypeCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_type_checkmark", "regular"));
pub const ScanTypeOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scan_type_off", "regular"));
pub const Scratchpad2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "scratchpad", "regular"));
pub const ScreenSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "screen_search", "regular"));
pub const Screenshot2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "screenshot", "regular"));
pub const ScreenshotRecord2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "screenshot_record", "regular"));
pub const Script2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "script", "regular"));
pub const Search2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "search", "regular"));
pub const SearchInfo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "search_info", "regular"));
pub const SearchSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "search_sparkle", "regular"));
pub const SearchSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "search_square", "regular"));
pub const SearchVisual2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "search_visual", "regular"));
pub const Seat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "seat", "regular"));
pub const SeatAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "seat_add", "regular"));
pub const SelectAllOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "select_all_off", "regular"));
pub const SelectAllOn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "select_all_on", "regular"));
pub const SelectObject2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "select_object", "regular"));
pub const SelectObjectSkew2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "select_object_skew", "regular"));
pub const SelectObjectSkewDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "select_object_skew_dismiss", "regular"));
pub const SelectObjectSkewEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "select_object_skew_edit", "regular"));
pub const Send2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "send", "regular"));
pub const SendBeaker2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "send_beaker", "regular"));
pub const SendClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "send_clock", "regular"));
pub const SendCopy2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "send_copy", "regular"));
pub const SendPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "send_person", "regular"));
pub const SerialPort2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "serial_port", "regular"));
pub const SerialPortOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "serial_port_off", "regular"));
pub const Server2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "server", "regular"));
pub const ServerLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "server_link", "regular"));
pub const ServiceBell2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "service_bell", "regular"));
pub const Settings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "settings", "regular"));
pub const SettingsChat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "settings_chat", "regular"));
pub const SettingsCogMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "settings_cog_multiple", "regular"));
pub const ShapeExclude2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shape_exclude", "regular"));
pub const ShapeIntersect2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shape_intersect", "regular"));
pub const ShapeOrganic2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shape_organic", "regular"));
pub const ShapeSubtract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shape_subtract", "regular"));
pub const ShapeUnion2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shape_union", "regular"));
pub const Shapes2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shapes", "regular"));
pub const Share2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share", "regular"));
pub const ShareAndroid2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_android", "regular"));
pub const ShareCloseTray2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_close_tray", "regular"));
pub const ShareIos2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_ios", "regular"));
pub const ShareMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_multiple", "regular"));
pub const ShareScreenPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_screen_person", "regular"));
pub const ShareScreenPersonOverlay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_screen_person_overlay", "regular"));
pub const ShareScreenPersonOverlayInside2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_screen_person_overlay_inside", "regular"));
pub const ShareScreenPersonP2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_screen_person_p", "regular"));
pub const ShareScreenStart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_screen_start", "regular"));
pub const ShareScreenStop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "share_screen_stop", "regular"));
pub const Shield2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield", "regular"));
pub const ShieldAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_add", "regular"));
pub const ShieldArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_arrow_right", "regular"));
pub const ShieldBadge2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_badge", "regular"));
pub const ShieldCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_checkmark", "regular"));
pub const ShieldDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_dismiss", "regular"));
pub const ShieldError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_error", "regular"));
pub const ShieldGlobe2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_globe", "regular"));
pub const ShieldKeyhole2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_keyhole", "regular"));
pub const ShieldLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_lock", "regular"));
pub const ShieldProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_prohibited", "regular"));
pub const ShieldQuestion2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_question", "regular"));
pub const ShieldSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_settings", "regular"));
pub const ShieldTask2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shield_task", "regular"));
pub const Shifts2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts", "regular"));
pub const Shifts30Minutes2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_30_minutes", "regular"));
pub const ShiftsActivity2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_activity", "regular"));
pub const ShiftsAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_add", "regular"));
pub const ShiftsAvailability2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_availability", "regular"));
pub const ShiftsCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_checkmark", "regular"));
pub const ShiftsDay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_day", "regular"));
pub const ShiftsOpen2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_open", "regular"));
pub const ShiftsProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_prohibited", "regular"));
pub const ShiftsQuestionMark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_question_mark", "regular"));
pub const ShiftsTeam2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shifts_team", "regular"));
pub const ShoppingBag2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag", "regular"));
pub const ShoppingBagAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_add", "regular"));
pub const ShoppingBagArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_arrow_left", "regular"));
pub const ShoppingBagCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_checkmark", "regular"));
pub const ShoppingBagDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_dismiss", "regular"));
pub const ShoppingBagPause2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_pause", "regular"));
pub const ShoppingBagPercent2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_percent", "regular"));
pub const ShoppingBagPlay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_play", "regular"));
pub const ShoppingBagTag2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shopping_bag_tag", "regular"));
pub const Shortpick2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "shortpick", "regular"));
pub const Showerhead2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "showerhead", "regular"));
pub const SignOut2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sign_out", "regular"));
pub const Signature2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "signature", "regular"));
pub const Sim2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sim", "regular"));
pub const SineWaveDots2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sine_wave_dots", "regular"));
pub const SkipBack102: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "skip_back_10", "regular"));
pub const SkipBack152: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "skip_back_15", "regular"));
pub const SkipForward102: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "skip_forward_10", "regular"));
pub const SkipForward152: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "skip_forward_15", "regular"));
pub const SkipForward302: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "skip_forward_30", "regular"));
pub const SkipForwardTab2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "skip_forward_tab", "regular"));
pub const SlashForward2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slash_forward", "regular"));
pub const Sleep2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sleep", "regular"));
pub const SlideAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_add", "regular"));
pub const SlideArrowForward2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_arrow_forward", "regular"));
pub const SlideArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_arrow_right", "regular"));
pub const SlideContent2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_content", "regular"));
pub const SlideEraser2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_eraser", "regular"));
pub const SlideGrid2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_grid", "regular"));
pub const SlideHide2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_hide", "regular"));
pub const SlideLayout2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_layout", "regular"));
pub const SlideLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_link", "regular"));
pub const SlideMicrophone2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_microphone", "regular"));
pub const SlideMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_multiple", "regular"));
pub const SlideMultipleArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_multiple_arrow_right", "regular"));
pub const SlideMultipleSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_multiple_search", "regular"));
pub const SlidePlay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_play", "regular"));
pub const SlideRecord2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_record", "regular"));
pub const SlideSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_search", "regular"));
pub const SlideSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_settings", "regular"));
pub const SlideSize2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_size", "regular"));
pub const SlideText2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text", "regular"));
pub const SlideTextCall2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_call", "regular"));
pub const SlideTextCursor2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_cursor", "regular"));
pub const SlideTextEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_edit", "regular"));
pub const SlideTextMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_multiple", "regular"));
pub const SlideTextPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_person", "regular"));
pub const SlideTextSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_sparkle", "regular"));
pub const SlideTextTitle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_title", "regular"));
pub const SlideTextTitleAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_title_add", "regular"));
pub const SlideTextTitleCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_title_checkmark", "regular"));
pub const SlideTextTitleEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_text_title_edit", "regular"));
pub const SlideTransition2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "slide_transition", "regular"));
pub const Smartwatch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "smartwatch", "regular"));
pub const SmartwatchDot2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "smartwatch_dot", "regular"));
pub const Snooze2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "snooze", "regular"));
pub const SoundSource2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sound_source", "regular"));
pub const SoundWaveCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sound_wave_circle", "regular"));
pub const SoundWaveCircleAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sound_wave_circle_add", "regular"));
pub const SoundWaveCircleSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sound_wave_circle_sparkle", "regular"));
pub const SoundWaveCircleSparkleOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sound_wave_circle_sparkle_off", "regular"));
pub const SoundWaveCircleSubtract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sound_wave_circle_subtract", "regular"));
pub const Space3d2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "space_3d", "regular"));
pub const Spacebar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "spacebar", "regular"));
pub const Sparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sparkle", "regular"));
pub const SparkleAction2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sparkle_action", "regular"));
pub const SparkleCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sparkle_circle", "regular"));
pub const SparkleCircleOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sparkle_circle_off", "regular"));
pub const SparkleInfo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sparkle_info", "regular"));
pub const SparkleOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sparkle_off", "regular"));
pub const SpatulaSpoon2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "spatula_spoon", "regular"));
pub const Speaker02: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_0", "regular"));
pub const Speaker12: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_1", "regular"));
pub const Speaker22: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_2", "regular"));
pub const SpeakerBluetooth2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_bluetooth", "regular"));
pub const SpeakerBox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_box", "regular"));
pub const SpeakerEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_edit", "regular"));
pub const SpeakerMute2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_mute", "regular"));
pub const SpeakerOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_off", "regular"));
pub const SpeakerSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_settings", "regular"));
pub const SpeakerUsb2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "speaker_usb", "regular"));
pub const SplitHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "split_horizontal", "regular"));
pub const SplitVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "split_vertical", "regular"));
pub const Sport2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport", "regular"));
pub const SportAmericanFootball2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_american_football", "regular"));
pub const SportBaseball2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_baseball", "regular"));
pub const SportBasketball2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_basketball", "regular"));
pub const SportCricketBall2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_cricket_ball", "regular"));
pub const SportCricketBat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_cricket_bat", "regular"));
pub const SportHockey2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_hockey", "regular"));
pub const SportSoccer2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sport_soccer", "regular"));
pub const Square2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square", "regular"));
pub const SquareArrowForward2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_arrow_forward", "regular"));
pub const SquareDovetailJoint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_dovetail_joint", "regular"));
pub const SquareHint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_hint", "regular"));
pub const SquareHintApps2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_hint_apps", "regular"));
pub const SquareHintHexagon2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_hint_hexagon", "regular"));
pub const SquareHintSparkles2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_hint_sparkles", "regular"));
pub const SquareMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_multiple", "regular"));
pub const SquareShadow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_shadow", "regular"));
pub const SquareTextArrowRepeatAll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "square_text_arrow_repeat_all", "regular"));
pub const Stack2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stack", "regular"));
pub const StackAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stack_add", "regular"));
pub const StackArrowForward2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stack_arrow_forward", "regular"));
pub const StackOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stack_off", "regular"));
pub const StackStar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stack_star", "regular"));
pub const StackVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stack_vertical", "regular"));
pub const Star2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star", "regular"));
pub const StarAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_add", "regular"));
pub const StarArrowBack2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_arrow_back", "regular"));
pub const StarArrowRightEnd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_arrow_right_end", "regular"));
pub const StarArrowRightStart2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_arrow_right_start", "regular"));
pub const StarCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_checkmark", "regular"));
pub const StarDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_dismiss", "regular"));
pub const StarEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_edit", "regular"));
pub const StarEmphasis2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_emphasis", "regular"));
pub const StarHalf2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_half", "regular"));
pub const StarLineHorizontal32: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_line_horizontal_3", "regular"));
pub const StarOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_off", "regular"));
pub const StarOneQuarter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_one_quarter", "regular"));
pub const StarProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_prohibited", "regular"));
pub const StarSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_settings", "regular"));
pub const StarThreeQuarter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "star_three_quarter", "regular"));
pub const Status2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "status", "regular"));
pub const Step2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "step", "regular"));
pub const Steps2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "steps", "regular"));
pub const Stethoscope2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stethoscope", "regular"));
pub const Sticker2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sticker", "regular"));
pub const StickerAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sticker_add", "regular"));
pub const Stop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stop", "regular"));
pub const Storage2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "storage", "regular"));
pub const StoreMicrosoft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "store_microsoft", "regular"));
pub const Stream2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "stream", "regular"));
pub const StreetSign2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "street_sign", "regular"));
pub const StyleGuide2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "style_guide", "regular"));
pub const SubGrid2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "sub_grid", "regular"));
pub const Subtitles2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "subtitles", "regular"));
pub const Subtract2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "subtract", "regular"));
pub const SubtractCircle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "subtract_circle", "regular"));
pub const SubtractParentheses2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "subtract_parentheses", "regular"));
pub const SubtractSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "subtract_square", "regular"));
pub const SurfaceEarbuds2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "surface_earbuds", "regular"));
pub const SurfaceHub2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "surface_hub", "regular"));
pub const SwimmingPool2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "swimming_pool", "regular"));
pub const SwipeDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "swipe_down", "regular"));
pub const SwipeRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "swipe_right", "regular"));
pub const SwipeUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "swipe_up", "regular"));
pub const Symbols2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "symbols", "regular"));
pub const Syringe2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "syringe", "regular"));
pub const System2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "system", "regular"));
pub const Tab2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab", "regular"));
pub const TabAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_add", "regular"));
pub const TabArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_arrow_left", "regular"));
pub const TabDesktop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop", "regular"));
pub const TabDesktopArrowClockwise2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_arrow_clockwise", "regular"));
pub const TabDesktopBottom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_bottom", "regular"));
pub const TabDesktopImage2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_image", "regular"));
pub const TabDesktopLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_link", "regular"));
pub const TabDesktopMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_multiple", "regular"));
pub const TabDesktopMultipleBottom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_multiple_bottom", "regular"));
pub const TabDesktopMultipleSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_multiple_sparkle", "regular"));
pub const TabDesktopSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_desktop_search", "regular"));
pub const TabGroup2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_group", "regular"));
pub const TabInPrivate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_in_private", "regular"));
pub const TabInprivateAccount2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_inprivate_account", "regular"));
pub const TabProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_prohibited", "regular"));
pub const TabShieldDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tab_shield_dismiss", "regular"));
pub const Table2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table", "regular"));
pub const TableAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_add", "regular"));
pub const TableAltText2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_alt_text", "regular"));
pub const TableArrowRepeatAll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_arrow_repeat_all", "regular"));
pub const TableArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_arrow_up", "regular"));
pub const TableBottomRow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_bottom_row", "regular"));
pub const TableCellAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_add", "regular"));
pub const TableCellCenter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_center", "regular"));
pub const TableCellCenterArrowRepeatAll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_center_arrow_repeat_all", "regular"));
pub const TableCellCenterEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_center_edit", "regular"));
pub const TableCellCenterLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_center_link", "regular"));
pub const TableCellCenterSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_center_search", "regular"));
pub const TableCellCross2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_cross", "regular"));
pub const TableCellCrossBrush2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_cross_brush", "regular"));
pub const TableCellEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cell_edit", "regular"));
pub const TableCellsMerge2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cells_merge", "regular"));
pub const TableCellsSplit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cells_split", "regular"));
pub const TableColumnTopBottom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_column_top_bottom", "regular"));
pub const TableColumnTopBottomArrowRepeatAll2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_column_top_bottom_arrow_repeat_all", "regular"));
pub const TableColumnTopBottomEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_column_top_bottom_edit", "regular"));
pub const TableColumnTopBottomLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_column_top_bottom_link", "regular"));
pub const TableColumnTopBottomSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_column_top_bottom_search", "regular"));
pub const TableCursor2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_cursor", "regular"));
pub const TableDeleteColumn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_delete_column", "regular"));
pub const TableDeleteRow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_delete_row", "regular"));
pub const TableDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_dismiss", "regular"));
pub const TableEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_edit", "regular"));
pub const TableFreezeColumn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_freeze_column", "regular"));
pub const TableFreezeColumnAndRow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_freeze_column_and_row", "regular"));
pub const TableFreezeColumnAndRowDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_freeze_column_and_row_dismiss", "regular"));
pub const TableFreezeColumnDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_freeze_column_dismiss", "regular"));
pub const TableFreezeRow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_freeze_row", "regular"));
pub const TableFreezeRowDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_freeze_row_dismiss", "regular"));
pub const TableInsertColumn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_insert_column", "regular"));
pub const TableInsertRow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_insert_row", "regular"));
pub const TableLightning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_lightning", "regular"));
pub const TableLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_link", "regular"));
pub const TableLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_lock", "regular"));
pub const TableMoveAbove2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_move_above", "regular"));
pub const TableMoveBelow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_move_below", "regular"));
pub const TableMoveLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_move_left", "regular"));
pub const TableMoveRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_move_right", "regular"));
pub const TableMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_multiple", "regular"));
pub const TableOffset2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_offset", "regular"));
pub const TableOffsetAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_offset_add", "regular"));
pub const TableOffsetLessThanOrEqualTo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_offset_less_than_or_equal_to", "regular"));
pub const TableOffsetSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_offset_settings", "regular"));
pub const TableResizeColumn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_resize_column", "regular"));
pub const TableResizeRow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_resize_row", "regular"));
pub const TableSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_search", "regular"));
pub const TableSelectRange2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_select_range", "regular"));
pub const TableSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_settings", "regular"));
pub const TableSimple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_simple", "regular"));
pub const TableSimpleCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_simple_checkmark", "regular"));
pub const TableSimpleExclude2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_simple_exclude", "regular"));
pub const TableSimpleInclude2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_simple_include", "regular"));
pub const TableSimpleMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_simple_multiple", "regular"));
pub const TableSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_sparkle", "regular"));
pub const TableStackAbove2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_stack_above", "regular"));
pub const TableStackBelow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_stack_below", "regular"));
pub const TableStackLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_stack_left", "regular"));
pub const TableStackRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_stack_right", "regular"));
pub const TableSwitch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "table_switch", "regular"));
pub const Tablet2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tablet", "regular"));
pub const TabletLaptop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tablet_laptop", "regular"));
pub const TabletSpeaker2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tablet_speaker", "regular"));
pub const Tabs2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tabs", "regular"));
pub const Tag2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag", "regular"));
pub const TagAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_add", "regular"));
pub const TagDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_dismiss", "regular"));
pub const TagEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_edit", "regular"));
pub const TagError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_error", "regular"));
pub const TagLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_lock", "regular"));
pub const TagMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_multiple", "regular"));
pub const TagOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_off", "regular"));
pub const TagPercent2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_percent", "regular"));
pub const TagQuestionMark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_question_mark", "regular"));
pub const TagReset2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_reset", "regular"));
pub const TagSearch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tag_search", "regular"));
pub const TapDouble2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tap_double", "regular"));
pub const TapSingle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tap_single", "regular"));
pub const Target2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "target", "regular"));
pub const TargetAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "target_add", "regular"));
pub const TargetArrow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "target_arrow", "regular"));
pub const TargetDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "target_dismiss", "regular"));
pub const TargetEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "target_edit", "regular"));
pub const TargetSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "target_sparkle", "regular"));
pub const TaskListAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_add", "regular"));
pub const TaskListLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_ltr", "regular"));
pub const TaskListRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_rtl", "regular"));
pub const TaskListSquareAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_square_add", "regular"));
pub const TaskListSquareDatabase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_square_database", "regular"));
pub const TaskListSquareLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_square_ltr", "regular"));
pub const TaskListSquarePerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_square_person", "regular"));
pub const TaskListSquareRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_square_rtl", "regular"));
pub const TaskListSquareSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "task_list_square_sparkle", "regular"));
pub const TasksApp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tasks_app", "regular"));
pub const Teaching2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "teaching", "regular"));
pub const TeardropBottomRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "teardrop_bottom_right", "regular"));
pub const Teddy2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "teddy", "regular"));
pub const Temperature2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "temperature", "regular"));
pub const TemperatureDegreeCelsius2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "temperature_degree_celsius", "regular"));
pub const TemperatureDegreeFahrenheit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "temperature_degree_fahrenheit", "regular"));
pub const Tent2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tent", "regular"));
pub const TetrisApp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tetris_app", "regular"));
pub const TextAddSpaceAfter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_add_space_after", "regular"));
pub const TextAddSpaceBefore2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_add_space_before", "regular"));
pub const TextAddT2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_add_t", "regular"));
pub const TextAlignCenter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_center", "regular"));
pub const TextAlignCenterRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_center_rotate_270", "regular"));
pub const TextAlignCenterRotate902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_center_rotate_90", "regular"));
pub const TextAlignDistributed2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_distributed", "regular"));
pub const TextAlignDistributedEvenly2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_distributed_evenly", "regular"));
pub const TextAlignDistributedVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_distributed_vertical", "regular"));
pub const TextAlignJustify2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify", "regular"));
pub const TextAlignJustifyLow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify_low", "regular"));
pub const TextAlignJustifyLow902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify_low_90", "regular"));
pub const TextAlignJustifyLowRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify_low_rotate_270", "regular"));
pub const TextAlignJustifyLowRotate902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify_low_rotate_90", "regular"));
pub const TextAlignJustifyRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify_rotate_270", "regular"));
pub const TextAlignJustifyRotate902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_justify_rotate_90", "regular"));
pub const TextAlignLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_left", "regular"));
pub const TextAlignLeftRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_left_rotate_270", "regular"));
pub const TextAlignLeftRotate902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_left_rotate_90", "regular"));
pub const TextAlignRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_right", "regular"));
pub const TextAlignRightRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_right_rotate_270", "regular"));
pub const TextAlignRightRotate902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_align_right_rotate_90", "regular"));
pub const TextArrowDownRightColumn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_arrow_down_right_column", "regular"));
pub const TextBold2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bold", "regular"));
pub const TextBoxSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_box_settings", "regular"));
pub const TextBulletList2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list", "regular"));
pub const TextBulletList2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_270", "regular"));
pub const TextBulletList902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_90", "regular"));
pub const TextBulletListAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_add", "regular"));
pub const TextBulletListLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_ltr", "regular"));
pub const TextBulletListLtr902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_ltr_90", "regular"));
pub const TextBulletListLtrRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_ltr_rotate_270", "regular"));
pub const TextBulletListRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_rtl", "regular"));
pub const TextBulletListSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_square", "regular"));
pub const TextBulletListSquareClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_square_clock", "regular"));
pub const TextBulletListSquareEdit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_square_edit", "regular"));
pub const TextBulletListSquareSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_square_sparkle", "regular"));
pub const TextBulletListSquareWarning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_square_warning", "regular"));
pub const TextBulletListTree2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_bullet_list_tree", "regular"));
pub const TextCaseLowercase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_case_lowercase", "regular"));
pub const TextCaseTitle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_case_title", "regular"));
pub const TextCaseUppercase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_case_uppercase", "regular"));
pub const TextChangeCase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_change_case", "regular"));
pub const TextClearFormatting2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_clear_formatting", "regular"));
pub const TextCollapse2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_collapse", "regular"));
pub const TextColor2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_color", "regular"));
pub const TextColumnOne2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_one", "regular"));
pub const TextColumnOneNarrow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_one_narrow", "regular"));
pub const TextColumnOneSemiNarrow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_one_semi_narrow", "regular"));
pub const TextColumnOneWide2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_one_wide", "regular"));
pub const TextColumnOneWideLightning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_one_wide_lightning", "regular"));
pub const TextColumnThree2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_three", "regular"));
pub const TextColumnTwo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_two", "regular"));
pub const TextColumnTwoLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_two_left", "regular"));
pub const TextColumnTwoRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_two_right", "regular"));
pub const TextColumnWide2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_column_wide", "regular"));
pub const TextContinuous2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_continuous", "regular"));
pub const TextDensity2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_density", "regular"));
pub const TextDescription2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_description", "regular"));
pub const TextDescriptionLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_description_ltr", "regular"));
pub const TextDescriptionRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_description_rtl", "regular"));
pub const TextDirectionHorizontalLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_horizontal_left", "regular"));
pub const TextDirectionHorizontalLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_horizontal_ltr", "regular"));
pub const TextDirectionHorizontalRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_horizontal_right", "regular"));
pub const TextDirectionHorizontalRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_horizontal_rtl", "regular"));
pub const TextDirectionRotate270Right2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_270_right", "regular"));
pub const TextDirectionRotate315Right2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_315_right", "regular"));
pub const TextDirectionRotate45Right2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_45_right", "regular"));
pub const TextDirectionRotate90Left2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_90_left", "regular"));
pub const TextDirectionRotate90Ltr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_90_ltr", "regular"));
pub const TextDirectionRotate90Right2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_90_right", "regular"));
pub const TextDirectionRotate90Rtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_rotate_90_rtl", "regular"));
pub const TextDirectionVertical2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_direction_vertical", "regular"));
pub const TextEditStyle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_edit_style", "regular"));
pub const TextEffects2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_effects", "regular"));
pub const TextEffectsSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_effects_sparkle", "regular"));
pub const TextExpand2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_expand", "regular"));
pub const TextField2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_field", "regular"));
pub const TextFirstLine2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_first_line", "regular"));
pub const TextFont2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_font", "regular"));
pub const TextFontInfo2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_font_info", "regular"));
pub const TextFontSize2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_font_size", "regular"));
pub const TextFontSizeOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_font_size_off", "regular"));
pub const TextFootnote2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_footnote", "regular"));
pub const TextGrammarArrowLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_arrow_left", "regular"));
pub const TextGrammarArrowRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_arrow_right", "regular"));
pub const TextGrammarCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_checkmark", "regular"));
pub const TextGrammarDismiss2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_dismiss", "regular"));
pub const TextGrammarLightning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_lightning", "regular"));
pub const TextGrammarSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_settings", "regular"));
pub const TextGrammarWand2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_grammar_wand", "regular"));
pub const TextHanging2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_hanging", "regular"));
pub const TextHeader12: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_1", "regular"));
pub const TextHeader1Lines2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_1_lines", "regular"));
pub const TextHeader1LinesCaret2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_1_lines_caret", "regular"));
pub const TextHeader22: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_2", "regular"));
pub const TextHeader2Lines2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_2_lines", "regular"));
pub const TextHeader2LinesCaret2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_2_lines_caret", "regular"));
pub const TextHeader32: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_3", "regular"));
pub const TextHeader3Lines2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_3_lines", "regular"));
pub const TextHeader3LinesCaret2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_3_lines_caret", "regular"));
pub const TextHeader42: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_4", "regular"));
pub const TextHeader4LinesCaret2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_4_lines_caret", "regular"));
pub const TextHeader52: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_5", "regular"));
pub const TextHeader62: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_header_6", "regular"));
pub const TextIndentDecrease2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease", "regular"));
pub const TextIndentDecreaseLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_ltr", "regular"));
pub const TextIndentDecreaseLtr902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_ltr_90", "regular"));
pub const TextIndentDecreaseLtrRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_ltr_rotate_270", "regular"));
pub const TextIndentDecreaseRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_rotate_270", "regular"));
pub const TextIndentDecreaseRotate902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_rotate_90", "regular"));
pub const TextIndentDecreaseRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_rtl", "regular"));
pub const TextIndentDecreaseRtl902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_rtl_90", "regular"));
pub const TextIndentDecreaseRtlRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_decrease_rtl_rotate_270", "regular"));
pub const TextIndentIncrease2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase", "regular"));
pub const TextIndentIncreaseLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_ltr", "regular"));
pub const TextIndentIncreaseLtr902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_ltr_90", "regular"));
pub const TextIndentIncreaseLtrRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_ltr_rotate_270", "regular"));
pub const TextIndentIncreaseRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_rotate_270", "regular"));
pub const TextIndentIncreaseRotate902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_rotate_90", "regular"));
pub const TextIndentIncreaseRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_rtl", "regular"));
pub const TextIndentIncreaseRtl902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_rtl_90", "regular"));
pub const TextIndentIncreaseRtlRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_indent_increase_rtl_rotate_270", "regular"));
pub const TextItalic2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_italic", "regular"));
pub const TextLineSpacing2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_line_spacing", "regular"));
pub const TextListAbcLowercaseLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_list_abc_lowercase_ltr", "regular"));
pub const TextListAbcUppercaseLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_list_abc_uppercase_ltr", "regular"));
pub const TextListRomanNumeralLowercase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_list_roman_numeral_lowercase", "regular"));
pub const TextListRomanNumeralUppercase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_list_roman_numeral_uppercase", "regular"));
pub const TextMore2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_more", "regular"));
pub const TextNumberFormat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_format", "regular"));
pub const TextNumberListLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_ltr", "regular"));
pub const TextNumberListLtr902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_ltr_90", "regular"));
pub const TextNumberListLtrRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_ltr_rotate_270", "regular"));
pub const TextNumberListRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_rotate_270", "regular"));
pub const TextNumberListRotate902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_rotate_90", "regular"));
pub const TextNumberListRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_rtl", "regular"));
pub const TextNumberListRtl902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_rtl_90", "regular"));
pub const TextNumberListRtlRotate2702: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_number_list_rtl_rotate_270", "regular"));
pub const TextParagraph2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_paragraph", "regular"));
pub const TextParagraphDirection2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_paragraph_direction", "regular"));
pub const TextParagraphDirectionLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_paragraph_direction_left", "regular"));
pub const TextParagraphDirectionRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_paragraph_direction_right", "regular"));
pub const TextPercent2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_percent", "regular"));
pub const TextPositionBehind2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_behind", "regular"));
pub const TextPositionFront2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_front", "regular"));
pub const TextPositionLine2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_line", "regular"));
pub const TextPositionSquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_square", "regular"));
pub const TextPositionSquareLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_square_left", "regular"));
pub const TextPositionSquareRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_square_right", "regular"));
pub const TextPositionThrough2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_through", "regular"));
pub const TextPositionTight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_tight", "regular"));
pub const TextPositionTopBottom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_position_top_bottom", "regular"));
pub const TextProofingTools2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_proofing_tools", "regular"));
pub const TextQuote2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_quote", "regular"));
pub const TextQuoteOpening2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_quote_opening", "regular"));
pub const TextSortAscending2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_sort_ascending", "regular"));
pub const TextSortDescending2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_sort_descending", "regular"));
pub const TextStrikethrough2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_strikethrough", "regular"));
pub const TextSubscript2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_subscript", "regular"));
pub const TextSuperscript2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_superscript", "regular"));
pub const TextT2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_t", "regular"));
pub const TextUnderline2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_underline", "regular"));
pub const TextUnderlineCharacterU2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_underline_character_u", "regular"));
pub const TextUnderlineDouble2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_underline_double", "regular"));
pub const TextWordCount2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_word_count", "regular"));
pub const TextWrap2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_wrap", "regular"));
pub const TextWrapOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "text_wrap_off", "regular"));
pub const Textbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox", "regular"));
pub const TextboxAlignBottom2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_bottom", "regular"));
pub const TextboxAlignBottomCenter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_bottom_center", "regular"));
pub const TextboxAlignBottomLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_bottom_left", "regular"));
pub const TextboxAlignBottomRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_bottom_right", "regular"));
pub const TextboxAlignBottomRotate902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_bottom_rotate_90", "regular"));
pub const TextboxAlignCenter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_center", "regular"));
pub const TextboxAlignMiddle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_middle", "regular"));
pub const TextboxAlignMiddleLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_middle_left", "regular"));
pub const TextboxAlignMiddleRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_middle_right", "regular"));
pub const TextboxAlignMiddleRotate902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_middle_rotate_90", "regular"));
pub const TextboxAlignTop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_top", "regular"));
pub const TextboxAlignTopCenter2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_top_center", "regular"));
pub const TextboxAlignTopLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_top_left", "regular"));
pub const TextboxAlignTopRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_top_right", "regular"));
pub const TextboxAlignTopRotate902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_align_top_rotate_90", "regular"));
pub const TextboxCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_checkmark", "regular"));
pub const TextboxMore2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_more", "regular"));
pub const TextboxRotate902: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_rotate_90", "regular"));
pub const TextboxSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "textbox_settings", "regular"));
pub const Thinking2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "thinking", "regular"));
pub const ThreatActor2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "threat_actor", "regular"));
pub const ThumbDislike2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "thumb_dislike", "regular"));
pub const ThumbLike2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "thumb_like", "regular"));
pub const ThumbLikeDislike2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "thumb_like_dislike", "regular"));
pub const TicketDiagonal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ticket_diagonal", "regular"));
pub const TicketHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "ticket_horizontal", "regular"));
pub const TimeAndWeather2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "time_and_weather", "regular"));
pub const TimePicker2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "time_picker", "regular"));
pub const Timeline2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "timeline", "regular"));
pub const Timer4: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "timer", "regular"));
pub const Timer102: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "timer_10", "regular"));
pub const Timer22: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "timer_2", "regular"));
pub const Timer32: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "timer_3", "regular"));
pub const TimerOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "timer_off", "regular"));
pub const ToggleLeft2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "toggle_left", "regular"));
pub const ToggleMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "toggle_multiple", "regular"));
pub const ToggleRight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "toggle_right", "regular"));
pub const Toolbox2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "toolbox", "regular"));
pub const TooltipQuote2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tooltip_quote", "regular"));
pub const TooltipQuoteOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tooltip_quote_off", "regular"));
pub const TopSpeed2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "top_speed", "regular"));
pub const Translate2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "translate", "regular"));
pub const TranslateAuto2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "translate_auto", "regular"));
pub const TranslateOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "translate_off", "regular"));
pub const Transmission2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "transmission", "regular"));
pub const TransparencySquare2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "transparency_square", "regular"));
pub const TrayItemAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tray_item_add", "regular"));
pub const TrayItemRemove2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tray_item_remove", "regular"));
pub const TreeDeciduous2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tree_deciduous", "regular"));
pub const Triangle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "triangle", "regular"));
pub const TriangleDown2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "triangle_down", "regular"));
pub const Trophy2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "trophy", "regular"));
pub const TrophyLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "trophy_lock", "regular"));
pub const TrophyOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "trophy_off", "regular"));
pub const Tv2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tv", "regular"));
pub const TvUsb2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "tv_usb", "regular"));
pub const Umbrella2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "umbrella", "regular"));
pub const UninstallApp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "uninstall_app", "regular"));
pub const Usb2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "usb", "regular"));
pub const UsbOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "usb_off", "regular"));
pub const UsbPlug2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "usb_plug", "regular"));
pub const UsbStick2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "usb_stick", "regular"));
pub const Vault2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vault", "regular"));
pub const VehicleBicycle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_bicycle", "regular"));
pub const VehicleBus2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_bus", "regular"));
pub const VehicleCab2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_cab", "regular"));
pub const VehicleCableCar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_cable_car", "regular"));
pub const VehicleCar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car", "regular"));
pub const VehicleCarCollision2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car_collision", "regular"));
pub const VehicleCarParking2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car_parking", "regular"));
pub const VehicleCarProfile2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car_profile", "regular"));
pub const VehicleCarProfileLtr2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car_profile_ltr", "regular"));
pub const VehicleCarProfileLtrClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car_profile_ltr_clock", "regular"));
pub const VehicleCarProfileRtl2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_car_profile_rtl", "regular"));
pub const VehicleMotorcycle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_motorcycle", "regular"));
pub const VehicleShip2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_ship", "regular"));
pub const VehicleSubway2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_subway", "regular"));
pub const VehicleSubwayClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_subway_clock", "regular"));
pub const VehicleTractor2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_tractor", "regular"));
pub const VehicleTruck2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_truck", "regular"));
pub const VehicleTruckBag2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_truck_bag", "regular"));
pub const VehicleTruckCheckmark2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_truck_checkmark", "regular"));
pub const VehicleTruckCube2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_truck_cube", "regular"));
pub const VehicleTruckProfile2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vehicle_truck_profile", "regular"));
pub const Video2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video", "regular"));
pub const Video3602: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_360", "regular"));
pub const VideoAdd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_add", "regular"));
pub const VideoBackgroundEffect2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_background_effect", "regular"));
pub const VideoBackgroundEffectHorizontal2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_background_effect_horizontal", "regular"));
pub const VideoBluetooth2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_bluetooth", "regular"));
pub const VideoChat2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_chat", "regular"));
pub const VideoClip2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_clip", "regular"));
pub const VideoClipMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_clip_multiple", "regular"));
pub const VideoClipOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_clip_off", "regular"));
pub const VideoClipOptimize2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_clip_optimize", "regular"));
pub const VideoClipWand2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_clip_wand", "regular"));
pub const VideoLink2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_link", "regular"));
pub const VideoMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_multiple", "regular"));
pub const VideoOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_off", "regular"));
pub const VideoPerson2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person", "regular"));
pub const VideoPersonCall2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_call", "regular"));
pub const VideoPersonClock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_clock", "regular"));
pub const VideoPersonOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_off", "regular"));
pub const VideoPersonPulse2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_pulse", "regular"));
pub const VideoPersonSparkle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_sparkle", "regular"));
pub const VideoPersonSparkleOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_sparkle_off", "regular"));
pub const VideoPersonStar2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_star", "regular"));
pub const VideoPersonStarOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_person_star_off", "regular"));
pub const VideoPlayPause2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_play_pause", "regular"));
pub const VideoProhibited2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_prohibited", "regular"));
pub const VideoSecurity2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_security", "regular"));
pub const VideoSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_settings", "regular"));
pub const VideoShort2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_short", "regular"));
pub const VideoShortMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_short_multiple", "regular"));
pub const VideoSwitch2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_switch", "regular"));
pub const VideoUsb2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "video_usb", "regular"));
pub const ViewDesktop2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "view_desktop", "regular"));
pub const ViewDesktopMobile2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "view_desktop_mobile", "regular"));
pub const Vip2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vip", "regular"));
pub const VirtualNetwork2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "virtual_network", "regular"));
pub const Voicemail2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "voicemail", "regular"));
pub const VoicemailShield2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "voicemail_shield", "regular"));
pub const Vote2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "vote", "regular"));
pub const WalkieTalkie2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "walkie_talkie", "regular"));
pub const Wallet2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wallet", "regular"));
pub const WalletCreditCard2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wallet_credit_card", "regular"));
pub const Wallpaper2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wallpaper", "regular"));
pub const Wand2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wand", "regular"));
pub const Warning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "warning", "regular"));
pub const WarningLockOpen2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "warning_lock_open", "regular"));
pub const Washer2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "washer", "regular"));
pub const Water2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "water", "regular"));
pub const WeatherBlowingSnow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_blowing_snow", "regular"));
pub const WeatherCloudy2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_cloudy", "regular"));
pub const WeatherDrizzle2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_drizzle", "regular"));
pub const WeatherDuststorm2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_duststorm", "regular"));
pub const WeatherFog2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_fog", "regular"));
pub const WeatherHailDay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_hail_day", "regular"));
pub const WeatherHailNight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_hail_night", "regular"));
pub const WeatherHaze2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_haze", "regular"));
pub const WeatherHumidity2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_humidity", "regular"));
pub const WeatherMoon2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_moon", "regular"));
pub const WeatherMoonOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_moon_off", "regular"));
pub const WeatherPartlyCloudyDay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_partly_cloudy_day", "regular"));
pub const WeatherPartlyCloudyNight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_partly_cloudy_night", "regular"));
pub const WeatherRain2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_rain", "regular"));
pub const WeatherRainShowersDay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_rain_showers_day", "regular"));
pub const WeatherRainShowersNight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_rain_showers_night", "regular"));
pub const WeatherRainSnow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_rain_snow", "regular"));
pub const WeatherSnow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_snow", "regular"));
pub const WeatherSnowShowerDay2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_snow_shower_day", "regular"));
pub const WeatherSnowShowerNight2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_snow_shower_night", "regular"));
pub const WeatherSnowflake2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_snowflake", "regular"));
pub const WeatherSqualls2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_squalls", "regular"));
pub const WeatherSunny2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_sunny", "regular"));
pub const WeatherSunnyHigh2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_sunny_high", "regular"));
pub const WeatherSunnyLow2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_sunny_low", "regular"));
pub const WeatherThunderstorm2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "weather_thunderstorm", "regular"));
pub const WebAsset2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "web_asset", "regular"));
pub const WheelchairAccess2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wheelchair_access", "regular"));
pub const Whiteboard2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "whiteboard", "regular"));
pub const WhiteboardOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "whiteboard_off", "regular"));
pub const Wifi12: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_1", "regular"));
pub const Wifi22: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_2", "regular"));
pub const Wifi32: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_3", "regular"));
pub const Wifi42: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_4", "regular"));
pub const WifiLock2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_lock", "regular"));
pub const WifiOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_off", "regular"));
pub const WifiWarning2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wifi_warning", "regular"));
pub const Window2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window", "regular"));
pub const WindowAd2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_ad", "regular"));
pub const WindowApps2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_apps", "regular"));
pub const WindowArrowUp2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_arrow_up", "regular"));
pub const WindowBrush2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_brush", "regular"));
pub const WindowDatabase2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_database", "regular"));
pub const WindowDevTools2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_dev_tools", "regular"));
pub const WindowFingerprint2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_fingerprint", "regular"));
pub const WindowMultiple2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_multiple", "regular"));
pub const WindowMultipleOff2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_multiple_off", "regular"));
pub const WindowNew2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_new", "regular"));
pub const WindowNewRotate1802: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_new_rotate_180", "regular"));
pub const WindowShield2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_shield", "regular"));
pub const WindowText2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_text", "regular"));
pub const WindowWrench2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "window_wrench", "regular"));
pub const WorkIq2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "work_iq", "regular"));
pub const Wrench2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wrench", "regular"));
pub const WrenchScrewdriver2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wrench_screwdriver", "regular"));
pub const WrenchSettings2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "wrench_settings", "regular"));
pub const XboxConsole2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "xbox_console", "regular"));
pub const XboxController2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "xbox_controller", "regular"));
pub const XboxControllerError2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "xbox_controller_error", "regular"));
pub const Xray2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "xray", "regular"));
pub const ZoomFit2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "zoom_fit", "regular"));
pub const ZoomIn2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "zoom_in", "regular"));
pub const ZoomOut2: super::FluentIcon = super::FluentIcon(super::PackIcon::new(super::IconPack::Fluent, "zoom_out", "regular"));
