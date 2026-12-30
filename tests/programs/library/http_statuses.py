"""The status codes and methods of HTTP."""

import http
from http import HTTPMethod, HTTPStatus

for status in HTTPStatus:
    print(repr(status), status, status.name, status.value, status.phrase, status.description)
    print(status.is_informational, status.is_success, status.is_redirection, end=" ")
    print(status.is_client_error, status.is_server_error)
for method in HTTPMethod:
    print(repr(method), method, method.name, method.value, method.description)

print(HTTPStatus.OK == 200, HTTPStatus.NOT_FOUND > 400, HTTPStatus(404), HTTPStatus["OK"], f"{HTTPStatus.GONE:5}|")
print(HTTPStatus.REQUEST_URI_TOO_LONG is HTTPStatus.URI_TOO_LONG, HTTPStatus.UNPROCESSABLE_ENTITY.name)
print(len(HTTPStatus), len(HTTPMethod), HTTPMethod.GET == "GET", HTTPMethod("PUT") is HTTPMethod.PUT)
print({HTTPStatus.OK: "fine"}[HTTPStatus(200)], http.HTTPStatus.OK + 1)
for number in (418, 999):
    try:
        print(repr(HTTPStatus(number)))
    except ValueError as error:
        print(error)
try:
    print(HTTPMethod("get"))
except ValueError as error:
    print(error)


def explain(status: HTTPStatus | int) -> str:
    match status:
        case HTTPStatus.OK:
            return "fine"
        case HTTPStatus.NOT_FOUND | HTTPStatus.GONE:
            return "missing"
        case _:
            return f"code {int(status)}"


print(explain(HTTPStatus.OK), explain(410), explain(HTTPStatus.IM_A_TEAPOT), explain(7))
