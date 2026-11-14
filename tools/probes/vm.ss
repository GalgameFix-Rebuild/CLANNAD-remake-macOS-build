command $hit():int{
 Z[1710] += 1
 return(1)
}
command $mark(property $value:int):int{
 Z[1740] = Z[1740] * 10 + $value
 return($value)
}
#Z00
syscom.set_syscom_menu_disable
F[0] = -7
F[1] = 3
Z[1700] = F[0] / F[1]
Z[1701] = F[0] % F[1]
F[0] = 7
F[1] = -3
Z[1702] = F[0] / F[1]
Z[1703] = F[0] % F[1]
F[0] = -8
Z[1704] = F[0] >> 1
F[0] = 2147483647
Z[1705] = F[0] + 1
Z[1710] = 0
F[0] = 0
Z[1711] = F[0] && $hit()
Z[1712] = Z[1710]
F[0] = 1
Z[1713] = F[0] || $hit()
Z[1714] = Z[1710]
F[0] = 0
switch(1){
case(0) F[0] += 1
case(1) F[0] += 10
case(2) F[0] += 100
}
Z[1720] = F[0]
Z[1721] = F[90]
Z[1722] = A[90]
Z[1723] = C[90]
Z[1730] = 0
Z[1710] = 0
F[0] = 0
if(F[0] && $hit()){Z[1730] = 10}
Z[1731] = Z[1710]
F[0] = 1
if(F[0] || $hit()){Z[1730] += 1}
Z[1732] = Z[1710]
Z[1740] = 0
Z[1741] = $mark(1) - $mark(2)
Z[1742] = Z[1740]
Z[1999] = 734921
syscom.end_game(0)
return
