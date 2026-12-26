#!/usr/bin/env python3
"""Loopback-only GVnc input driver for a disposable Weston test display.

Requires gvnc and Python GObject introspection. Credentials are supplied through
OUTPOST_TEST_VNC_USER/PASSWORD; no authentication implementation is duplicated.
"""
import os
import socket
import sys
import gi

gi.require_version("GVnc", "1.0")
from gi.repository import GVnc, GLib

port, path = sys.argv[1:]
loop = GLib.MainLoop()
connection = GVnc.Connection.new()
listener = socket.socket(socket.AF_UNIX)


def credentials(client, _types):
    client.set_credential(GVnc.ConnectionCredential.USERNAME, os.environ["OUTPOST_TEST_VNC_USER"])
    client.set_credential(GVnc.ConnectionCredential.PASSWORD, os.environ["OUTPOST_TEST_VNC_PASSWORD"])
    client.set_credential(GVnc.ConnectionCredential.CLIENTNAME, "Outpost isolated GTK tests")


def request(_source, _condition):
    client, _ = listener.accept()
    with client:
        client.settimeout(2)
        fields = client.recv(256).decode().split()
        if fields[0] == "pointer":
            x, y, mask = map(int, fields[1:])
            ok = connection.pointer_event(mask, x, y)
        elif fields[0] == "key":
            down, key = map(int, fields[1:])
            ok = connection.key_event(bool(down), key, 0)
        else:
            ok = False
        client.sendall(b"ok" if ok else b"error")
    return GLib.SOURCE_CONTINUE


def ready(_client):
    listener.bind(path)
    os.chmod(path, 0o600)
    listener.listen(4)
    GLib.io_add_watch(listener, GLib.IO_IN, request)


def fail(_client, message):
    print(message, file=sys.stderr)
    loop.quit()


# Weston/NeatVNC advertises ARD (30); GVnc handles the authenticated transport.
connection.connect("vnc-auth-choose-type", lambda c, _types: c.set_auth_type(30))
connection.connect("vnc-auth-credential", credentials)
connection.connect("vnc-initialized", ready)
connection.connect("vnc-auth-failure", fail)
connection.connect("vnc-error", fail)
connection.connect("vnc-disconnected", lambda _c: loop.quit())
connection.open_host("127.0.0.1", port)
GLib.timeout_add_seconds(180, lambda: (loop.quit(), GLib.SOURCE_REMOVE)[1])
loop.run()
