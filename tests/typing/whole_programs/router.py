"""A tiny web framework without the web: decorators that register functions."""


class Request:
    def __init__(self, method, path, body=""):
        self.method = method
        self.path = path
        self.body = body
        self.params = {}


class Response:
    def __init__(self, body, status=200):
        self.body = body
        self.status = status

    def __str__(self):
        return f"{self.status} {self.body}"


class App:
    def __init__(self):
        self.routes = []
        self.before = []

    def route(self, pattern, method="GET"):
        def register(handler):
            self.routes.append((method, pattern.split("/"), handler))
            return handler

        return register

    def use(self, middleware):
        self.before.append(middleware)
        return middleware

    def match(self, pattern, path):
        parts = path.split("/")
        if len(parts) != len(pattern):
            return None
        params = {}
        for wanted, part in zip(pattern, parts):
            if wanted.startswith(":"):
                params[wanted[1:]] = part
            elif wanted != part:
                return None
        return params

    def handle(self, request):
        for check in self.before:
            response = check(request)
            if response is not None:
                return response
        for method, pattern, handler in self.routes:
            params = self.match(pattern, request.path)
            if method == request.method and params is not None:
                request.params = params
                return handler(request)
        return Response("not found", 404)


app = App()
users = {"1": "ann", "2": "bob"}


@app.route("/")
def index(request):
    return Response("hello")


@app.route("/users/:id")
def user(request):
    name = users.get(request.params["id"])
    if name is None:
        return Response("no such user", 404)
    return Response(name)


@app.route("/users", method="POST")
def create(request):
    number = str(len(users) + 1)
    users[number] = request.body
    return Response(number, status=201)


@app.use
def only_short(request):
    if len(request.body) > 10:
        return Response("too long", 413)
    return None


for request in [
    Request("GET", "/"),
    Request("GET", "/users/2"),
    Request("GET", "/users/9"),
    Request("POST", "/users", "cid"),
    Request("GET", "/users/3"),
    Request("POST", "/users", "x" * 20),
    Request("PUT", "/"),
]:
    print(request.method, request.path, "->", app.handle(request))
