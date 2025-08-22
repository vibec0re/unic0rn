
HAS:
  CANVAS 640x480 !! !! 
  RIGHT SIDE OF TERM SCREEN typ OVERLAY
  
  MUST LOOK VIBEC0RE

PROTOCOL:

transport: STDIO

when output special sequence:
  -> not to xterm
  -> Show CANVAS overlay
  -> use int10h procol:
     CLR: clear
     BLIT: put pixels
     - RGB888
     - [x, y, w, h, data...]
     - draw on CANVAS buffer

when output special squence:
  -> HIDE overlay 
