"""Fixed, real-input Preview scope. Visible actor/status checked independently in actual captures."""
import hashlib,json,time
def run(c):
    original=(c.options.project/"project.json").read_bytes()
    before=json.loads(original)
    def h(data):return hashlib.sha256(data).hexdigest()
    def witness(name):
        saved=(c.project/"project.json").read_bytes()
        assert json.loads(saved)==before, "Preview unexpectedly changed the saved project"
        c.record("saved-model-asserted",capture=name,sha256=h(saved))
    witness("0-start")
    # The normal Preview shortcut opens Play from the fixture Start. The actor label
    # and expected actual status are confirmed from these fresh physical captures.
    for name,key in (("1-play","Space"),("2-step","Up"),("3-pause","Space")):
        c.step(name)
        c.key(key)
        time.sleep(.55)
        c.capture(name)
        witness(name)
    c.step("4-save")
    c.key("Ctrl+S")
    time.sleep(.55)
    c.capture("4-save")
    witness("4-save")
