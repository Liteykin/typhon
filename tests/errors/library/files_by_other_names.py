import io
from io import TextIOWrapper as Text

print(Text(io.BytesIO(b"a")).read())
