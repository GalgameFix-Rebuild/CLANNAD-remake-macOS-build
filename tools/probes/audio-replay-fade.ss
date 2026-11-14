#Z00
syscom.set_syscom_menu_disable
syscom.set_all_volume(255)
syscom.set_bgm_volume(255)
syscom.set_bgmfade_onoff(0)
bgm.set_volume(255)
timewait(500)
bgm.play("BGM10B")
timewait(2000)
Z[1800] = bgm.get_play_pos
bgm.stop(1000)
timewait(200)
Z[1801] = bgm.get_play_pos
bgm.play("BGM10B")
Z[1802] = bgm.get_play_pos
timewait(1500)
Z[1803] = bgm.get_play_pos
bgm.stop(1000)
timewait(1500)
Z[1804] = bgm.get_play_pos
bgm.play("BGM10B")
Z[1805] = bgm.get_play_pos
timewait(1000)
Z[1806] = bgm.get_play_pos
bgm.stop(0)
Z[1999] = 734921
syscom.end_game(0)
return
