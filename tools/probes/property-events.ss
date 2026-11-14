#Z00
syscom.set_syscom_menu_disable
syscom.set_all_volume(0)
front.object[50].init
front.object[50].create("SIRO")
front.object[50].disp = 1
front.object[50].tr = 999
Z[1598] = front.object[50].tr
front.object[50].tr = -250
Z[1599] = front.object[50].tr
counter[0].start
counter[1].start_real
front.object[50].tr_eve.set(255,1000,0,0)
front.object[50].x_eve.set(100,1000,0,0)
F[0] = 0
while(F[0] < 11){
 Z[1600+F[0]] = counter[0].get
 Z[1620+F[0]] = counter[1].get
 Z[1640+F[0]] = front.object[50].tr
 Z[1660+F[0]] = front.object[50].x
 Z[1760+F[0]] = front.object[50].tr_eve.check
 timewait(100)
 F[0] += 1
}
bgm.play("BGM01")
timewait(200)
counter[0].start
bgm.stop(1000)
Z[1750] = counter[0].get
timewait(1000)
Z[1751] = counter[0].get
Z[1999] = 734921
syscom.end_game(0)
return
