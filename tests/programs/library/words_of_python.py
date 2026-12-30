import keyword
from keyword import iskeyword, issoftkeyword

print(keyword.kwlist)
print(keyword.softkwlist)
for word in ("if", "If", "match", "type", "lazy", "_", "", "print", "None", "async"):
    print(word, iskeyword(word), issoftkeyword(word))
