import sys
import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Gdk", "4.0")
from gi.repository import Gdk, GLib, Gtk

GLib.set_prgname("slintphedit-color")
Gtk.init()
loop = GLib.MainLoop()
dialog = Gtk.ColorChooserDialog(title="SlintPhEdit — Color", modal=True)
dialog.set_use_alpha(False)
color = Gdk.RGBA()
color.parse(sys.argv[1])
dialog.set_rgba(color)
dialog.props.show_editor = True
dialog.set_resizable(True)
dialog.set_size_request(440, 420)


def respond(window, response):
    if response == Gtk.ResponseType.OK:
        rgb = window.get_rgba()
        print(*(round(v * 255) for v in (rgb.red, rgb.green, rgb.blue)), sep=",")
    window.destroy()
    loop.quit()


dialog.connect("response", respond)
dialog.present()
loop.run()
