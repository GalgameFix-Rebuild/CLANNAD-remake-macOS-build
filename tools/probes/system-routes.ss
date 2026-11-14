#Z00
syscom.set_syscom_menu_enable
syscom.set_save_enable_flag(1)
syscom.set_save_exist_flag(1)
syscom.set_load_enable_flag(1)
syscom.set_load_exist_flag(1)
Z[1900] = 0
savepoint()
syscom.call_save_menu
timewait(300)
Z[1902] = Z[1900]
syscom.call_load_menu
timewait(300)
Z[1903] = Z[1900]
Z[1999] = 734921
syscom.end_game(0)
return
#Z10
Z[1900] += 10
return
#Z11
Z[1900] += 100
return
