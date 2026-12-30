"""A matrix with operators, powers and a determinant."""


class Matrix:
    def __init__(self, rows):
        self.rows = rows
        self.height = len(rows)
        self.width = len(rows[0]) if rows else 0

    @classmethod
    def identity(cls, size):
        return cls([[1.0 if x == y else 0.0 for x in range(size)] for y in range(size)])

    def __getitem__(self, at):
        y, x = at
        return self.rows[y][x]

    def __eq__(self, other):
        return isinstance(other, Matrix) and self.rows == other.rows

    def __add__(self, other):
        return Matrix([[a + b for a, b in zip(p, q)] for p, q in zip(self.rows, other.rows)])

    def __mul__(self, other):
        result = []
        for row in self.rows:
            line = []
            for x in range(other.width):
                line.append(sum(row[i] * other[i, x] for i in range(self.width)))
            result.append(line)
        return Matrix(result)

    def scale(self, factor):
        return Matrix([[factor * v for v in row] for row in self.rows])

    def transposed(self):
        return Matrix([[row[x] for row in self.rows] for x in range(self.width)])

    def determinant(self):
        rows = [row[:] for row in self.rows]
        result = 1.0
        for i in range(self.height):
            pivot = None
            for j in range(i, self.height):
                if rows[j][i] != 0:
                    pivot = j
                    break
            if pivot is None:
                return 0.0
            if pivot != i:
                rows[i], rows[pivot] = rows[pivot], rows[i]
                result = -result
            result *= rows[i][i]
            for j in range(i + 1, self.height):
                factor = rows[j][i] / rows[i][i]
                for k in range(i, self.width):
                    rows[j][k] -= factor * rows[i][k]
        return result

    def __repr__(self):
        return "\n".join(" ".join(f"{v:6.2f}" for v in row) for row in self.rows)


def power(matrix, n):
    if n == 0:
        return Matrix.identity(matrix.height)
    half = power(matrix, n // 2)
    result = half * half
    return result * matrix if n % 2 else result


a = Matrix([[1.0, 2.0], [3.0, 4.0]])
b = Matrix([[0.0, 1.0], [1.0, 0.0]])
print(a + b)
print(a * b)
print(power(a, 5))
print(a.determinant(), a.transposed()[0, 1], a.scale(0.5)[1, 1])
print(a == b, a * Matrix.identity(2) == a)
