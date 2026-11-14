// Negative fixture: this supplied engine rejects intevent command code 13.
// A timeout/error dialog is expected; no completion marker is accepted.
#Z00
front.object[50].init
front.object[50].create("SIRO")
F[0] = front.object[50].tr_eve.get_event_value
Z[1999] = 734921
syscom.end_game(0)
return
