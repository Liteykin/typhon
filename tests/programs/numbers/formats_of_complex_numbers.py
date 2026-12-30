"""Formats of complex numbers, and which of them Python refuses."""

NUMBER = 1234.5 - 2j

for how in (".2f", ",.1f", "_.3e", "+g", "x<20", "x<020", "*^+25,", ".6,f", ".5_g", "#.0f", ">30.1f"):
    print(how, "|", format(NUMBER, how), "|")
for how in ("020", "<020", ">020", "=20", ",x", "_x", "x", "_s", "s", "_c", ",n", ".3_n", "_,f", ".", "5.3ff"):
    try:
        print(how, format(NUMBER, how))
    except ValueError as error:
        print(how, "|", error)
