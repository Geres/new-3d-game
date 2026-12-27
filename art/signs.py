"""Знаки завдань над людьми: знак оклику кличе по нове завдання, галочка показує, де його здати.
python3 art/signs.py → game/assets/icons/q_*.png"""
import os, cairocffi as c
A = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../game/assets/icons/')
N = 192


def gem(k, z):
    k.move_to(96, 96 - z); k.line_to(96 + z, 96); k.line_to(96, 96 + z); k.line_to(96 - z, 96); k.close_path()


def badge(name, col, mark):
    s = c.ImageSurface(c.FORMAT_ARGB32, N, N); k = c.Context(s); k.set_line_join(c.LINE_JOIN_ROUND); k.set_line_cap(c.LINE_CAP_ROUND)
    gem(k, 82); k.set_source_rgba(.05, .03, .02, .96); k.fill_preserve(); k.set_line_width(12); k.stroke()
    g = c.LinearGradient(0, 20, 0, 172)
    g.add_color_stop_rgb(0, *[min(1, q * 1.18 + .08) for q in col]); g.add_color_stop_rgb(1, *[q * .78 for q in col])
    gem(k, 74); k.set_source(g); k.fill()
    gem(k, 63); k.set_source_rgba(1, 1, 1, .45); k.set_line_width(3); k.stroke()
    k.set_source_rgb(.09, .05, .03)
    if mark == '!':
        k.move_to(84, 48); k.line_to(108, 48); k.line_to(102, 108); k.line_to(90, 108); k.close_path(); k.fill_preserve(); k.set_line_width(5); k.stroke()
        k.arc(96, 131, 11, 0, 7); k.fill()
    else:
        k.set_line_width(19); k.move_to(63, 97); k.line_to(87, 122); k.line_to(130, 70); k.stroke()
    s.write_to_png(A + name + '.png')


badge('q_take', (.36, .74, 1.), '!')
badge('q_give', (.42, .9, .36), 'v')
badge('q_give_main', (1., .8, .32), 'v')
badge('q_take_main', (1., .8, .32), '!')
