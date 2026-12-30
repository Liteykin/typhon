"""A `*` in a pattern without brackets around it."""

x = [1]
match x:
    case *a:
        print(a)
match x:
    case [1] | *b:
        print(b)
