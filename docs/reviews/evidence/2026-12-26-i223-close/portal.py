import subprocess
import sys
import time

from gi.repository import Gio, GLib

mode, probe = sys.argv[1:]
root = "/org/freedesktop/portal/desktop"
name = "org.freedesktop.portal.Desktop"
iface = "org.freedesktop.portal.FileChooser"
connection = Gio.bus_get_sync(Gio.BusType.SESSION, None)
request_name = connection.call_sync(
    "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "RequestName",
    GLib.Variant("(su)", (name, 4)), GLib.VariantType.new("(u)"), Gio.DBusCallFlags.NONE, 1000, None
)
assert request_name.unpack() == (1,), request_name

interface = Gio.DBusNodeInfo.new_for_xml("""
<node>
  <interface name="org.freedesktop.portal.FileChooser">
    <method name="OpenFile">
      <arg type="s" direction="in"/><arg type="s" direction="in"/>
      <arg type="a{sv}" direction="in"/><arg type="o" direction="out"/>
    </method>
    <property name="version" type="u" access="read"/>
  </interface>
</node>
""").interfaces[0]

pending = []
controller = {}

def call(conn, sender, _path, _iface, _method, parameters, invocation):
    parent, title, opts = parameters.unpack()
    assert opts["directory"] is True and opts["modal"] is True and opts["accept_label"] == "Open"
    request = root + "/request/" + sender[1:].replace(".", "_") + "/" + opts["handle_token"]
    if mode == "no-reply":
        pending.append(invocation)
        return
    if mode == "method-error":
        invocation.return_dbus_error("org.freedesktop.portal.Error.Failed", "Injected error")
        return
    if mode == "method-cancel":
        invocation.return_dbus_error("org.freedesktop.portal.Error.Cancelled", "Injected cancel")
        return
    invocation.return_value(GLib.Variant("(o)", (request,)))
    if mode == "abandon":
        def owner_changed(*args):
            _name, _old, new = args[-1].unpack()
            if new == "":
                controller["abandoned"] = time.monotonic()
        conn.signal_subscribe(
            "org.freedesktop.DBus", "org.freedesktop.DBus", "NameOwnerChanged",
            "/org/freedesktop/DBus", sender, Gio.DBusSignalFlags.NONE, owner_changed,
        )
        return
    open("waiting","w").close()
    import os
    while not os.path.exists("reply"): time.sleep(.05)
    code = {"cancel": 1, "failed": 2}.get(mode, 0)
    uris = {
        "selected": ["file:///tmp/s58%20chosen"],
        "non-utf8": ["file:///tmp/s58-%FF"],
        "nonlocal": ["smb://server/s58"],
    }.get(mode, [])
    results = {"uris": GLib.Variant("as", uris)} if code == 0 else {}
    conn.emit_signal(
        sender, request, "org.freedesktop.portal.Request", "Response",
        GLib.Variant("(ua{sv})", (code, results)),
    )

def get(*_args):
    return GLib.Variant("u", 4)

if mode != "no-interface":
    connection.register_object(root, interface, call, get, None)

loop = GLib.MainLoop()
open("ready","w").close()
loop.run()
