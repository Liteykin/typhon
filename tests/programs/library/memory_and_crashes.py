"""What a program can ask and tell `gc` and `faulthandler`."""

import faulthandler
import gc

gc.collect()
print(gc.isenabled(), gc.get_threshold(), gc.garbage, gc.get_debug(), gc.get_freeze_count())
gc.disable()
print(gc.isenabled())
gc.set_threshold(500, 5)
print(gc.get_threshold())
gc.enable()
gc.freeze()
gc.unfreeze()
_ = gc.isenabled()
try:
    gc.collect(3)
except ValueError as error:
    print(error)
faulthandler.enable()
print(faulthandler.is_enabled(), faulthandler.disable(), faulthandler.disable(), faulthandler.is_enabled())
