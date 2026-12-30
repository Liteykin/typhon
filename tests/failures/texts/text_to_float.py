"""`float` of texts, of which the last is no number."""

for text in ["1.5e3", "nan", " -inf ", "1.5x"]:
    print(float(text))
