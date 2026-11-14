command $capture(property $resume:int){
 Z[1700] = A[7]
 Z[1701] = B[7]
 Z[1702] = C[7]
 Z[1703] = D[7]
 Z[1704] = E[7]
 Z[1705] = F[7]
 Z[1706] = G[7]
 Z[1707] = Z[7]
 Z[1710] = S[7] == "S-A"
 Z[1711] = M[7] == "M-A"
 Z[1712] = namae_local[1] == "NL-A"
 Z[1713] = namae_global[1] == "NG-A"
 Z[1720] = $resume
 Z[1740] = front.object[0].x
 Z[1741] = front.object[100].x
 Z[1742] = front.object[0].tr
 Z[1743] = front.object[100].tr
 Z[1744] = back.object[0].x
 Z[1999] = 734922
 syscom.end_game(0)
 return
}
#Z00
syscom.set_syscom_menu_disable
syscom.set_save_enable_flag(1)
syscom.set_load_enable_flag(1)
A[7] = 11
B[7] = 12
C[7] = 13
D[7] = 14
E[7] = 15
F[7] = 16
G[7] = 17
Z[7] = 18
S[7] = "S-A"
M[7] = "M-A"
namae_local[1] = "NL-A"
namae_global[1] = "NG-A"
front.object[0].init
front.object[0].create("KURO")
front.object[0].x = 17
front.object[0].tr = 177
front.object[100].init
front.object[100].create("SIRO")
front.object[100].x = 27
front.object[100].tr = 155
back.object[0].init
back.object[0].create("KURO")
back.object[0].x = 37
savepoint()
if(syscom.get_system_extra_int_value(0) == 1){$capture(1)}
syscom.quick_save(0,0,1)
if(syscom.get_system_extra_int_value(0) == 1){$capture(2)}
Z[1999] = 734921
syscom.end_game(0)
return
#Z01
A[7] = 111
B[7] = 112
C[7] = 113
D[7] = 114
E[7] = 115
F[7] = 116
G[7] = 117
Z[7] = 118
S[7] = "S-B"
M[7] = "M-B"
namae_local[1] = "NL-B"
namae_global[1] = "NG-B"
front.object[0].x = 117
front.object[100].x = 127
front.object[0].tr = 77
front.object[100].tr = 55
back.object[0].x = 137
syscom.quick_load(0,0,1,1)
$capture(3)
return
