"""Capture a native X11 client directly; avoids ImageMagick import stalls."""
import ctypes as C
import ctypes.util
from PIL import Image


class XImage(C.Structure):
    _fields_=[('width',C.c_int),('height',C.c_int),('xoffset',C.c_int),('format',C.c_int),
              ('data',C.c_void_p),('byte_order',C.c_int),('bitmap_unit',C.c_int),
              ('bitmap_bit_order',C.c_int),('bitmap_pad',C.c_int),('depth',C.c_int),
              ('bytes_per_line',C.c_int),('bits_per_pixel',C.c_int),
              ('red_mask',C.c_ulong),('green_mask',C.c_ulong),('blue_mask',C.c_ulong)]


def capture_window(display,window,target):
    x=C.CDLL(ctypes.util.find_library('X11'))
    x.XOpenDisplay.argtypes=[C.c_char_p];x.XOpenDisplay.restype=C.c_void_p
    x.XCloseDisplay.argtypes=[C.c_void_p]
    x.XGetGeometry.argtypes=[C.c_void_p,C.c_ulong,C.POINTER(C.c_ulong),C.POINTER(C.c_int),C.POINTER(C.c_int),*[C.POINTER(C.c_uint)]*4]
    x.XGetImage.argtypes=[C.c_void_p,C.c_ulong,C.c_int,C.c_int,C.c_uint,C.c_uint,C.c_ulong,C.c_int]
    x.XGetImage.restype=C.POINTER(XImage);x.XDestroyImage.argtypes=[C.POINTER(XImage)]
    conn=x.XOpenDisplay(display.encode());assert conn,'Cannot connect to isolated X11 display'
    shot=None
    try:
        root=C.c_ulong();left=C.c_int();top=C.c_int();width=C.c_uint();height=C.c_uint();border=C.c_uint();depth=C.c_uint()
        assert x.XGetGeometry(conn,window,C.byref(root),C.byref(left),C.byref(top),C.byref(width),C.byref(height),C.byref(border),C.byref(depth))
        shot=x.XGetImage(conn,window,0,0,width.value,height.value,C.c_ulong(-1).value,2);assert shot
        im=shot.contents
        assert im.bits_per_pixel==32 and im.byte_order==0 and (im.red_mask,im.green_mask,im.blue_mask)==(0xff0000,0xff00,0xff)
        raw=C.string_at(im.data,im.bytes_per_line*im.height)
        Image.frombytes('RGB',(im.width,im.height),raw,'raw','BGRX',im.bytes_per_line,1).save(target,compress_level=1)
    finally:
        if shot:x.XDestroyImage(shot)
        x.XCloseDisplay(conn)
