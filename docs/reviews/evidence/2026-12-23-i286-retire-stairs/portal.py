"""portal.py FOLDER EDITOR ARGS...: run the editor on this session bus with a folder picker that always picks FOLDER."""
import subprocess, sys
from pathlib import Path
from gi.repository import Gio, GLib

folder, *editor = sys.argv[1:]
root, bus = "/org/freedesktop/portal/desktop", Gio.bus_get_sync(Gio.BusType.SESSION, None)
bus.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "RequestName",
              GLib.Variant("(su)", ("org.freedesktop.portal.Desktop", 4)), None, Gio.DBusCallFlags.NONE, 1000, None)
interface = Gio.DBusNodeInfo.new_for_xml("""<node><interface name="org.freedesktop.portal.FileChooser">
<method name="OpenFile"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="a{sv}" direction="in"/>
<arg type="o" direction="out"/></method><property name="version" type="u" access="read"/></interface></node>""").interfaces[0]


def pick(conn, sender, _path, _interface, _method, parameters, invocation):
    request = f"{root}/request/{sender[1:].replace('.', '_')}/{parameters.unpack()[2]['handle_token']}"
    invocation.return_value(GLib.Variant("(o)", (request,)))
    results = {"uris": GLib.Variant("as", [Path(folder).as_uri()])}
    conn.emit_signal(sender, request, "org.freedesktop.portal.Request", "Response", GLib.Variant("(ua{sv})", (0, results)))


bus.register_object(root, interface, pick, lambda *_: GLib.Variant("u", 4), None)
loop, child = GLib.MainLoop(), subprocess.Popen(editor)
GLib.timeout_add(50, lambda: child.poll() is None or loop.quit())
loop.run()
sys.exit(child.returncode)
