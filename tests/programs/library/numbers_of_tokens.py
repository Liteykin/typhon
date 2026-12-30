import token
from token import EXACT_TOKEN_TYPES, tok_name

print(tok_name, EXACT_TOKEN_TYPES)
print(token.NAME, token.OP, token.N_TOKENS, token.NT_OFFSET)
for number in (0, 1, 255, 256, 300):
    print(token.ISTERMINAL(number), token.ISNONTERMINAL(number), token.ISEOF(number))
