"""Inner classes with the same name twice, or with the name of a method."""


class A:
    SIZE = 3
    ROWS = [SIZE for _ in range(2)]


class C:
    class In:
        pass

    def f(self) -> int:
        return len([In()])


class E:
    class In:
        pass

    class In:
        def f(self) -> int:
            return 1


class F(C):
    class In:
        pass


class G:
    class In:
        pass

    def In(self) -> int:
        return 1
