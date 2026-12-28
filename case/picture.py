"""Pictures of the deck, made in Blender from the sizes that `pnpm case` writes.

    blender -b --factory-startup -P case/picture.py -- case/out/deck-8-modules.json screen.png case/out

It makes six pictures: front, above, behind, with modules, open and inside.
A ruler and a bank card show the size. Names of pictures at the end make only those. Every run looks the same: the seed is fixed. It also saves a .blend file to look around in.
Blender can only be told what to do in Python. No size of the deck is written here.
"""

import json
import math
import sys
import textwrap
from pathlib import Path

import bpy
from mathutils import Vector

# Settings. Millimetres, and colours as in the app.
PICTURE = (2400, 1600)
SAMPLES = 160
COLOURS = {
    "case": "#c3c6cc",
    "white key": "#f3efe6",
    "black key": "#1a181e",
    "pad": "#ff9d5c",
    "button": "#57506a",
    "knob": "#24212b",
    "mark": "#ffffff",
    "glass": "#050406",
    "table": "#cfc8bd",
    "socket": "#0d0c10",
    "metal": "#b9bcc4",
    "slider": "#f3efe6",
    "Battery, 4 cells": "#4fae6a",
    "Board for charging": "#7a5fb0",
    "Left speaker": "#8f7a55",
    "Right speaker": "#8f7a55",
    "Microphone": "#b9bcc4",
    "Raspberry Pi 4": "#2f7d4f",
    "Heat sink": "#b9bcc4",
    "Insulation": "#e6d9b8",
    "Room for a fan": "#8a8f98",
    "foot": "#151417",
    "case words": "#1a181e",
    "SSD": "#c2564b",
    "Theremin board": "#a0527f",
    "Second power board": "#7a5fb0",
    "USB hub": "#c9a24a",
    "Audio board": "#3d6fb5",
    "Mic board": "#3f9aa8",
    "Output board": "#6a7fd0",
    "module": "#b4b7be",
    "Socket": "#e8e4da",
    "Module socket": "#ff9d5c",
    "post": "#7d7689",
    "sound": "#e0574f",
    "data": "#4f8fe0",
    "power": "#f0c23c",
    "dark mark": "#1a181e",
    "strings": "#ff9d5c",
    "ruler": "#f0d264",
    "card": "#3d6fb5",
    "Room for the USB plug of the Pico": "#8a8f98",
    "Pico": "#3b8f8a",
}
# The case is bare aluminium.
METAL = {"case", "module", "metal", "Heat sink"}
# How far things stand out of the front.
OUT = {"key": 1.6, "pad": 1.8, "button": 1.2, "knob": 11.0, "slider": 7.0}
# The cap of a slider, along its way and across it.
CAP = (7, 13)
GAP = 0.3
ROUND = 0.5
# How deep the glass lies below the front.
GLASS = 1.2
# How far the front half moves up and back in the open picture.
LIFT = (0, 175, 95)
LETTERS = 2.3
# Names on the parts inside, and after how many letters a new line begins.
LARGE_LETTERS = 5
LINE = 15
SOCKET_LETTERS = 3.4
# How high the cables go up between two things.
WIRE_LIFT = 4

BLACK_KEYS = {1, 3, 6, 8, 10}

# To show how large the deck is: rulers along its width, its depth and its height, and a bank card (ISO 7810).
INCH = 25.4
RULER = {"wide": 28, "thick": 1.2, "away": 14}
CARD = (85.6, 54)


def colour(name):
    def linear(value):
        return value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4

    text = name if name.startswith("#") else COLOURS[name]
    return tuple(linear(int(text[at : at + 2], 16) / 255) for at in (1, 3, 5)) + (1,)


def material(name, rough=0.55, clear=0.0):
    known = bpy.data.materials.get(name)
    if known:
        return known
    made = bpy.data.materials.new(name)
    shader = made.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = colour(name)
    shader.inputs["Roughness"].default_value = rough
    shader.inputs["Metallic"].default_value = 0.85 if name in METAL else 0
    shader.inputs["Coat Weight"].default_value = clear
    return made


def shining(picture):
    """What the screen shows, lit from behind."""
    made = bpy.data.materials.new("Screen picture")
    nodes, links = made.node_tree.nodes, made.node_tree.links
    nodes.clear()
    image = nodes.new("ShaderNodeTexImage")
    image.image = bpy.data.images.load(str(picture))
    light = nodes.new("ShaderNodeEmission")
    output = nodes.new("ShaderNodeOutputMaterial")
    links.new(image.outputs["Color"], light.inputs["Color"])
    links.new(light.outputs["Emission"], output.inputs["Surface"])
    return made


def add(name, vertices, faces, look, parent):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices, [], faces)
    mesh.materials.append(look)
    made = bpy.data.objects.new(name, mesh)
    made.parent = parent
    bpy.context.collection.objects.link(made)
    return made


def outline(x, y, width, height, corner, steps=10):
    """A rounded shape, seen from the front. In the sizes y goes down, here it goes up."""
    corner = max(corner, 0.01)
    middles = [
        (x + width - corner, -(y + corner), 0),
        (x + corner, -(y + corner), 90),
        (x + corner, -(y + height - corner), 180),
        (x + width - corner, -(y + height - corner), 270),
    ]
    angles = [math.radians(90 * step / steps) for step in range(steps + 1)]
    return [
        (mx + corner * math.cos(math.radians(start) + a), my + corner * math.sin(math.radians(start) + a))
        for mx, my, start in middles
        for a in angles
    ]


def circle(x, y, across, steps=96):
    turn = [2 * math.pi * step / steps for step in range(steps)]
    middle = (x + across / 2, -(y + across / 2))
    return [(middle[0] + across / 2 * math.cos(a), middle[1] + across / 2 * math.sin(a)) for a in turn]


def raised(name, below, above, low, high, look, parent, soft=0.0):
    """A solid with one shape below and another above."""
    count = len(below)
    vertices = [(x, y, low) for x, y in below] + [(x, y, high) for x, y in above]
    sides = [(at, (at + 1) % count, count + (at + 1) % count, count + at) for at in range(count)]
    faces = [tuple(reversed(range(count))), tuple(range(count, 2 * count)), *sides]
    made = add(name, vertices, faces, look, parent)
    if soft:
        rounding = made.modifiers.new("Rounded edges", "BEVEL")
        rounding.width = soft
        rounding.segments = 4
        rounding.limit_method = "ANGLE"
        rounding.angle_limit = math.radians(50)
    return made


def shape_of(item, more=0.0, corner=1.2):
    x, y, width, height = (item[side] for side in ("x", "y", "width", "height"))
    if item["shape"] == "round":
        return circle(x - more, y - more, width + 2 * more)
    return outline(x - more, y - more, width + 2 * more, height + 2 * more, corner + more)


def cut(whole, cutters):
    """Takes all of these out of the whole at once."""
    bpy.ops.object.select_all(action="DESELECT")
    for cutter in cutters:
        cutter.select_set(True)
    bpy.context.view_layer.objects.active = cutters[0]
    if len(cutters) > 1:
        bpy.ops.object.join()
    tool = cutters[0]
    hole = whole.modifiers.new("Holes", "BOOLEAN")
    hole.object = tool
    hole.solver = "EXACT"
    bpy.ops.object.select_all(action="DESELECT")
    whole.select_set(True)
    bpy.context.view_layer.objects.active = whole
    bpy.ops.object.modifier_apply(modifier=hole.name)
    bpy.data.objects.remove(tool)


def make_front(deck, parent):
    look = material("case")
    whole = outline(0, 0, deck["width"], deck["height"], deck["corner"])
    front = raised("Case.Front", whole, whole, -deck["wall"], 0, look, parent)
    glass = {**deck["glass"], "shape": "square"}
    cutters = [
        raised(f"Hole.{item['name']}", shape_of(item, GAP), shape_of(item, GAP), -9, 9, look, parent)
        for item in deck["front"]
        if not item.get("window")
    ]
    cutters += [
        raised("Hole.Slider", shape_of(slot), shape_of(slot), -9, 9, look, parent)
        for slot in ({**item["window"], "shape": "square"} for item in deck["sliders"])
    ]
    cutters += [
        raised("Hole.Sound", round_hole(hole), round_hole(hole), -9, 9, look, parent) for hole in deck["soundHoles"]
    ]
    slope = raised("Hole.Slope", shape_of(glass, 0, 0.5), shape_of(glass, 1.6, 0.5), -0.8, 0.8, look, parent)
    straight = raised("Hole.Screen", shape_of(glass, 0, 0.5), shape_of(glass, 0, 0.5), -9, 0.1, look, parent)
    cut(front, [slope])
    cut(front, [straight])
    cut(front, cutters)
    edge = front.modifiers.new("Rounded edges", "BEVEL")
    edge.width, edge.segments = 0.35, 3
    edge.limit_method, edge.angle_limit = "ANGLE", math.radians(50)
    return front


def make_back(deck, parent):
    look, wall = material("case"), deck["wall"]
    width, height, corner, thick = (deck[side] for side in ("width", "height", "corner", "thickness"))
    whole = outline(0, 0, width, height, corner)
    back = raised("Case.Back", whole, whole, -thick, -wall - 0.05, look, parent, 1.2)
    room = outline(wall, wall, width - 2 * wall, height - 2 * wall, corner - wall)
    cut(back, [raised("Hole.Inside", room, room, -thick + wall, 9, look, parent)])
    make_sockets(deck, back, parent)
    across, tall = deck["foot"]["across"], deck["foot"]["height"]
    for at, (x, y) in enumerate(deck["feet"]):
        shape = circle(x - across / 2, y - across / 2, across, 48)
        raised(f"Foot {at + 1}", shape, shape, -thick - tall, -thick, material("foot", 0.9), parent, 0.8)
    back.modifiers.move(0, len(back.modifiers) - 1)
    return back


def make_combo(port, into, parent):
    """The face of a socket for two kinds of plug: a ring, and a hole for the big plug in its middle."""
    name = port["name"]
    face = in_edge(port, 22.5, 22.5, 0.4, f"Face.{name}", material("black key"), parent, True)
    face.location += into * 0.8
    plug = in_edge(port, 9, 9, 0.2, f"Plug.{name}", material("metal", 0.3), parent, True)
    plug.location += into * 0.6
    dark = in_edge(port, 7, 7, 0.2, f"Dark.{name}", material("socket", 0.3), parent, True)
    dark.location += into * 0.4


def make_strings(module, x, parent):
    """Ridges to slide a finger over, from the back to the player."""
    side, count = 10, 13
    plate = outline(x + side, module["y"] + side, module["width"] - 2 * side, module["height"] - 2 * side, 3)
    raised("Strum plate.Plate", plate, plate, -1, 0.6, material("black key", 0.3), parent, 0.4)
    step = (module["height"] - 2 * side - 8) / count
    for at in range(count):
        ridge = outline(x + side + 4, module["y"] + side + 4 + (at + 0.5) * step - 1, module["width"] - 2 * side - 8, 2, 0.9)
        raised(f"Strum plate.String {at + 1}", ridge, ridge, 0, 1.6, material("strings", 0.5), parent, 0.5)


def make_antennas(module, x, parent):
    """One for the note, upright, and one for how loud it is, lying down."""
    look, top = material("metal", 0.2), module["y"] + 12
    rod = circle(x + 14, top, 5, 32)
    raised("Theremin.Note", rod, rod, -2, 190, look, parent, 1)
    bpy.ops.mesh.primitive_torus_add(major_radius=30, minor_radius=2.2, major_segments=96, minor_segments=24)
    loop = bpy.context.object
    loop.name, loop.parent = "Theremin.Loudness", parent
    loop.location = (x - 30, -(module["y"] + module["height"] - 40), -12)
    loop.data.materials.append(look)


def make_modules(deck, parent):
    """An idea of what is hooked on. Only where they go and how large they may be comes from the plan."""
    for module in deck["modules"]:
        x = deck["width"] + 0.4 if module["edge"] == "right" else -module["width"] - 0.4
        body = outline(x, module["y"], module["width"], module["height"], 6)
        raised(module["name"], body, body, -deck["thickness"], 0, material("module"), parent, 1)
        (make_strings if module["edge"] == "right" else make_antennas)(module, x, parent)
        make_words(module["name"], {**module, "x": x, "y": module["y"] + module["height"] - 8, "height": 4}, 0, parent, 3)


def make_marks(name, places, parent):
    """Short lines on a ruler, as one thing: where along it, how long, and from which side."""
    high, half, wide = RULER["thick"] + 0.03, 0.12, RULER["wide"]
    lines = [(x, 0, -long) if on_top else (x, -wide, long - wide) for x, long, on_top in places]
    corners = [
        corner
        for x, start, end in lines
        for corner in ((x - half, min(start, end), high), (x + half, min(start, end), high), (x + half, max(start, end), high), (x - half, max(start, end), high))
    ]
    faces = [tuple(range(at * 4, at * 4 + 4)) for at in range(len(lines))]
    add(name, corners, faces, material("dark mark"), parent)


def make_ruler(name, inches, parent, turned=0):
    """Inches on one side and centimetres on the other."""
    long, wide, thick = inches * INCH, RULER["wide"], RULER["thick"]
    shape = outline(-3, 0, long + 6, wide, 1.5)
    raised(name, shape, shape, 0, thick, material("ruler", 0.6), parent, 0.2)
    quarters = [(at * INCH / 4, {0: 7, 2: 5}.get(at % 4, 3), True) for at in range(inches * 4 + 1)]
    millimetres = [(at, {0: 6, 5: 4}.get(at % 10, 2.5), False) for at in range(int(long) + 1)]
    make_marks(f"{name}.Marks", quarters + millimetres, parent)
    for at in range(1, inches + 1):
        make_words(str(at), {"x": at * INCH - 5, "y": 7, "width": 4, "height": 4}, thick, parent, 4.5, "dark mark", turned)
    for at in range(1, int(long / 10) + 1):
        make_words(str(at), {"x": at * 10 - 2, "y": wide - 10, "width": 4, "height": 4}, thick, parent, 3, "dark mark", turned)
    if not turned:
        make_words("inch", {"x": 3, "y": 8, "width": 5, "height": 3}, thick, parent, 3, "dark mark")
        make_words("cm", {"x": 2, "y": wide - 10, "width": 4, "height": 4}, thick, parent, 3, "dark mark")


def standing(name, place, parent_turn=0):
    """A ruler that stands on the table, to read how high the deck is."""
    foot = group(name, 0)
    foot.location, foot.rotation_euler.z = place, math.radians(parent_turn)
    ruler = group(f"{name}.Ruler", 0, foot)
    ruler.rotation_mode = "ZYX"
    ruler.rotation_euler = (math.pi / 2, 0, math.pi / 2)
    make_ruler(f"{name}.Body", 3, ruler, -90)
    return ruler


def lying(name, inches, place, turn=0):
    """A ruler on the table."""
    made = group(name, 0)
    made.location, made.rotation_euler.z = place, math.radians(turn)
    make_ruler(f"{name}.Body", inches, made)
    return made


def written(name, words, place, turn=0):
    """The real size, on the table next to its ruler. It begins at this place."""
    made = group(name, 0)
    made.location, made.rotation_euler.z = place, math.radians(turn)
    make_words(words, {"x": 0, "y": 0, "width": 0, "height": 0}, 0.1, made, 8, "dark mark")
    return made


def in_both(size):
    return f"{size / INCH:.1f} in  /  {size:.0f} mm"


def make_sizes(deck):
    """What lies beside the deck, and in which pictures."""
    high = deck["thickness"] + deck["foot"]["height"]
    side, front, table = deck["width"] / 2, deck["height"] / 2, -high
    away, broad = RULER["away"], RULER["wide"]
    long = 12 if deck["width"] <= 12 * INCH else 14
    beyond = max((module["width"] for module in deck["modules"] if module["edge"] == "right"), default=16)
    wide, deep, tall = in_both(deck["width"]), in_both(deck["height"]), f"{in_both(high)} with feet"
    low, right = -front - away - broad, side + beyond
    card = group("Size.Card", side - CARD[0])
    card.location.y, card.location.z = low - 8, table
    shape = outline(0, 0, *CARD, 3.2)
    raised("Card", shape, shape, 0, 0.8, material("card", 0.4), card, 0.1)
    make_words("Bank card", {"x": 0, "y": 0, "width": CARD[0], "height": CARD[1]}, 0.8, card, 7)
    return {
        lying("Size.Width", long, (-side, -front - away, table)): ("front", "above", "modules", "inside"),
        written("Size.Width words", wide, (-side + 60, low - 10, table)): ("front", "above", "modules", "inside"),
        lying("Size.Depth", 8, (-side - away, front, table), -90): ("front", "above", "inside"),
        written("Size.Depth words", deep, (-side - away - broad - 9, 0, table), 90): ("front", "above", "inside"),
        lying("Size.Depth right", 8, (right + away, -front, table), 90): ("modules",),
        written("Size.Depth right words", deep, (right + away + broad + 9, 0, table), 90): ("modules",),
        standing("Size.Height", (side + 6, -front, table)): ("above", "modules"),
        written("Size.Height words", tall, (side + 58, -front - 8, table)): ("above", "modules"),
        card: ("above", "modules"),
        lying("Size.Width behind", long, (side, front + away, table), 180): ("behind",),
        written("Size.Width behind words", wide, (side - 60, front + away + broad + 10, table), 180): ("behind",),
        lying("Size.Depth behind", 8, (side + away, -front, table), 90): ("behind",),
        written("Size.Depth behind words", deep, (side + away + broad + 9, 0, table), -90): ("behind",),
        standing("Size.Height behind", (-side - 6, front, table), 180): ("behind",),
        written("Size.Height behind words", tall, (-side - 58, front + 8, table), 180): ("behind",),
    }


def round_hole(hole):
    half = hole["across"] / 2
    return circle(hole["x"] - half, hole["y"] - half, hole["across"], 20)


def in_edge(port, wide, high, deep, name, look, parent, is_round=False):
    """A block in an edge, from outside to `deep` behind it."""
    middle, low, far = port["at"], -port["depth"] - port.get("lower", 0), port.get("far", 0)
    end = port.get("end", 0)
    if port["edge"] == "back":
        block = outline(middle - wide / 2, -1, wide, deep + 1, 0.01)
    elif port["edge"] == "front":
        block = outline(middle - wide / 2, end - deep, wide, deep + 1, 0.01)
    elif port["edge"] == "right":
        block = outline(far - deep, middle - wide / 2, deep + 1, wide, 0.01)
    else:
        block = outline(-1, middle - wide / 2, deep + 1, wide, 0.01)
    if not is_round:
        return raised(name, block, block, low - high / 2, low + high / 2, look, parent)
    turn = [2 * math.pi * step / 48 for step in range(48)]
    ring = [(wide / 2 * math.cos(a), wide / 2 * math.sin(a)) for a in turn]
    made = raised(name, ring, ring, -1, deep, look, parent)
    if port["edge"] == "back":
        made.rotation_euler, made.location = (math.pi / 2, 0, 0), (middle, 0, low)
    elif port["edge"] == "front":
        made.rotation_euler, made.location = (-math.pi / 2, 0, 0), (middle, -end, low)
    elif port["edge"] == "right":
        made.rotation_euler, made.location = (0, -math.pi / 2, 0), (far, -middle, low)
    else:
        made.rotation_euler, made.location = (0, math.pi / 2, 0), (0, -middle, low)
    return made


# The way into the case from each edge.
INTO = {"back": (0, -1, 0), "front": (0, 1, 0), "left": (1, 0, 0), "right": (-1, 0, 0)}


def make_plate(port, into, parent):
    """The plate of an XLR socket outside, its dark opening and its two screws."""
    plate, name = port["plate"], port["name"]
    in_edge(port, plate["width"], plate["height"], 0, f"Plate.{name}", material("black key"), parent)
    ring = in_edge(port, 21, 21, 0.2, f"Ring.{name}", material("metal", 0.3), parent, True)
    ring.location -= into * 0.25
    dark = in_edge(port, 18.5, 18.5, 0.2, f"Dark.{name}", material("socket", 0.3), parent, True)
    dark.location -= into * 0.4
    for side in (-0.5, 0.5):
        across, down = plate["screws"]
        place = {**port, "at": port["at"] + side * across, "depth": port["depth"] + side * down}
        in_edge(place, 4.5, 4.5, 0.2, f"Screw.{name}", material("metal", 0.3), parent, True).location -= into * 0.4


def make_sockets(deck, back, parent):
    """Cuts the holes, and puts something dark behind them, as a socket has."""
    look, wall, cutters = material("case"), deck["wall"], []
    place = {"depth": deck["portDepth"] + wall, "far": deck["width"], "end": deck["height"]}
    for port in deck["ports"]:
        port, into = {**port, **place}, Vector(INTO[port["edge"]])
        (wide, high), is_round = port["opening"], port.get("isRound", False)
        cutters.append(in_edge(port, wide, high, wall + 1, f"Hole.{port['name']}", look, parent, is_round))
        sits = in_edge(port, wide + 2, high + 2, 4, f"Socket.{port['name']}", material("socket", 0.3), parent, is_round)
        # In the wall itself, so that it hides the block that stands for the room behind it.
        sits.location += into * (wall - 0.6)
        if port.get("plate"):
            make_plate(port, into, parent)
        if port.get("lower"):
            make_combo(port, into, parent)
        for side in (-1, 1) if port.get("screws") else ():
            beside = {**port, "at": port["at"] + side * port["screws"] / 2}
            head = in_edge(beside, 5, 5, 0.2, f"Screw.{port['name']}", material("metal", 0.3), parent, True)
            head.location -= into * 0.2
    for nut in deck["nuts"]:
        in_edge({**nut, **place}, 5.5, 5.5, 0.2, nut["name"], material("metal", 0.3), parent, True).location += Vector(INTO[nut["edge"]]) * 0.6
    for slot in deck["edgeSlots"]:
        air = {"edge": "back", "at": slot["x"] + slot["width"] / 2, "depth": deck["portDepth"] + wall}
        cutters.append(in_edge(air, slot["width"], slot["height"], wall + 1, "Hole.Air", look, parent))
    cut(back, cutters)


def make_slider(item, parent):
    """The cap stands somewhere on its way, as after playing."""
    slot, is_up = item["window"], item["height"] > item["width"]
    along, over = CAP
    middle = (slot["x"] + slot["width"] / 2, slot["y"] + slot["height"] / 2)
    wide, high = (over, along) if is_up else (along, over)
    x, y, top = middle[0] - wide / 2, middle[1] - high / 2, OUT["slider"]
    base, narrow = outline(x, y, wide, high, 1), outline(x + 0.8, y + 0.8, wide - 1.6, high - 1.6, 1)
    raised(item["name"], base, narrow, 0.6, top, material("slider", 0.4), parent, 0.6)
    mark = outline(x + 1.4, middle[1] - 0.4, wide - 2.8, 0.8, 0.2) if is_up else outline(middle[0] - 0.4, y + 1.4, 0.8, high - 2.8, 0.2)
    raised(f"{item['name']}.Line", mark, mark, top - 0.5, top + 0.05, material("socket"), parent)
    stem = outline(middle[0] - 1, middle[1] - 1, 2, 2, 0.2)
    raised(f"{item['name']}.Stem", stem, stem, -3, 1, material("metal"), parent)
    name_at = {"x": item["x"], "y": item["y"] - 4.5, "width": item["width"], "height": 5}
    make_words(item["name"], name_at if is_up else {**name_at, "y": item["y"] - 3.2}, 0, parent, LETTERS, "case words")


def make_words(text, item, high, parent, size, look="mark", turned=0):
    letters = bpy.data.curves.new(f"Words.{text}", "FONT")
    letters.body = text
    letters.size = size
    letters.align_x, letters.align_y = "CENTER", "CENTER"
    letters.extrude = 0.02
    letters.materials.append(material(look))
    made = bpy.data.objects.new(f"Words.{text}", letters)
    made.location = (item["x"] + item["width"] / 2, -(item["y"] + item["height"] / 2), high + 0.03)
    made.rotation_euler.z = math.radians(turned)
    made.parent = parent
    bpy.context.collection.objects.link(made)


def make_knob(item, parent):
    look, high = material("knob", 0.4), OUT["knob"]
    raised(item["name"], shape_of(item), shape_of(item, -0.8), -1, high, look, parent, 0.8)
    middle, top = item["x"] + item["width"] / 2, item["y"] + 1.6
    line = outline(middle - 0.5, top, 1, 4.4, 0.4)
    raised(f"{item['name']}.Line", line, line, high - 0.5, high + 0.05, material("mark"), parent)


def make_key(item, parent):
    is_black = (int(item["name"].split()[1]) - 1) % 12 in BLACK_KEYS
    look = material("black key" if is_black else "white key", 0.35)
    raised(item["name"], shape_of(item), shape_of(item), -6, OUT["key"], look, parent, ROUND)


def make_strum(item, parent):
    """Built in: a dark plate in the front, with a ridge for every string."""
    shape, count = shape_of(item, 0, 2), 12
    raised("Strum plate", shape, shape, -3, 0.5, material("black key", 0.3), parent, 0.4)
    step = (item["height"] - 8) / count
    for at in range(count):
        ridge = outline(item["x"] + 3, item["y"] + 4 + (at + 0.5) * step - 1, item["width"] - 6, 2, 0.9)
        raised(f"Strum plate.String {at + 1}", ridge, ridge, 0, 1.4, material("strings", 0.5), parent, 0.5)


def make_built_in_antennas(deck, parent):
    """Screwed into their sockets: one upright for the note, a loop for how loud it is."""
    ports = {port["name"]: port for port in deck["ports"]}
    if "Note antenna" not in ports:
        return
    look, low = material("metal", 0.2), -deck["portDepth"] - deck["wall"]
    note, loud = ports["Note antenna"]["at"], ports["Loudness antenna"]["at"]
    in_edge({**ports["Note antenna"], "depth": -low, "far": deck["width"] + 14}, 6, 6, 14, "Theremin.Arm", look, parent, True)
    rod = circle(deck["width"] + 11, note - 3, 6, 32)
    raised("Theremin.Note", rod, rod, low - 3, 190, look, parent, 1)
    bpy.ops.mesh.primitive_torus_add(major_radius=34, minor_radius=2.4, major_segments=96, minor_segments=24)
    loop = bpy.context.object
    loop.name, loop.parent = "Theremin.Loudness", parent
    loop.location = (-46, -loud, low)
    loop.data.materials.append(look)
    turn = [2 * math.pi * step / 32 for step in range(32)]
    ring = [(2.5 * math.cos(a), 2.5 * math.sin(a)) for a in turn]
    arm = raised("Theremin.Loop arm", ring, ring, 0, 14, look, parent)
    arm.rotation_euler, arm.location = (0, math.pi / 2, 0), (-13, -loud, low)


def make_controls(deck, parent):
    for item in deck["keys"]:
        make_key(item, parent)
    for item in deck["pads"]:
        raised(item["name"], shape_of(item, 0, 1.8), shape_of(item, 0, 1.8), -6, OUT["pad"], material("pad", 0.7), parent, ROUND)
    for item in deck["knobs"]:
        make_knob(item, parent)
    for item in deck["sliders"]:
        make_slider(item, parent)
    for item in deck["front"]:
        if item["name"] == "Strum plate":
            make_strum(item, parent)
    for item in deck["buttons"] + deck["arrows"]:
        raised(item["name"], shape_of(item), shape_of(item), -6, OUT["button"], material("button"), parent, ROUND)
        is_sign = len(item["name"]) <= 2
        make_words(item["name"], item, OUT["button"], parent, LETTERS * (1.6 if is_sign else 1))


def make_screen(deck, picture, parent):
    screen, lit = deck["screen"], deck["picture"]
    shape = shape_of(screen, 0, 1)
    raised("Screen", shape, shape, -screen["depth"], -GLASS, material("glass", 0.08, 1.0), parent, 0.3)
    left, top = lit["x"], -lit["y"]
    right, bottom = left + lit["width"], top - lit["height"]
    high = -GLASS + 0.02
    corners = [(left, bottom, high), (right, bottom, high), (right, top, high), (left, top, high)]
    shown = add("Screen.Picture", corners, [(0, 1, 2, 3)], picture, parent)
    places = shown.data.uv_layers.new(name="Picture").data
    for place, spot in zip(places, [(0, 0), (1, 0), (1, 1), (0, 1)]):
        place.uv = spot


def seen_of(item, others):
    """The largest part of it that nothing lies on, for its name."""
    x, y, width, height = (item[side] for side in ("x", "y", "width", "height"))
    for other in others:
        left, top = max(x, other["x"]), max(y, other["y"])
        right, bottom = min(x + width, other["x"] + other["width"]), min(y + height, other["y"] + other["height"])
        if other["z"] >= item["z"] or left >= right or top >= bottom:
            continue
        free = [
            (x, y, left - x, height),
            (right, y, x + width - right, height),
            (x, y, width, top - y),
            (x, bottom, width, y + height - bottom),
        ]
        x, y, width, height = max(free, key=lambda part: part[2] * part[3])
    return {"x": x, "y": y, "width": width, "height": height}


def make_wires(deck, parent):
    """A cable from thing to thing. Each goes up a little, so that all of them can be seen."""
    places = {item["name"]: item for item in deck["front"] + deck["inside"] + deck["sockets"]}

    def end_of(item, other):
        """The middle of its top, moved towards the other one but not out of it."""
        def along(side, size):
            middle, reach = item[side] + item[size] / 2, item[size] / 2 - 2
            away = other[side] + other[size] / 2 - middle
            return middle + max(-reach, min(reach, away))
        return Vector((along("x", "width"), -along("y", "height"), -deck["wall"] - item["z"] - 0.5))

    for at, (start, end, kind) in enumerate(deck["wires"]):
        first, last = end_of(places[start], places[end]), end_of(places[end], places[start])
        curve = bpy.data.curves.new(f"Wire.{start} to {end}", "CURVE")
        curve.dimensions, curve.bevel_depth, curve.bevel_resolution = "3D", 0.9, 6
        line = curve.splines.new("BEZIER")
        line.bezier_points.add(1)
        top = WIRE_LIFT + at % 4 * 1.5
        for point, place, other in zip(line.bezier_points, (first, last), (last, first)):
            point.co = place
            aim = place + (other - place) * 0.25
            point.handle_left = point.handle_right = (aim.x, aim.y, top)
        curve.materials.append(material(kind, 0.45))
        made = bpy.data.objects.new(curve.name, curve)
        made.parent = parent
        bpy.context.collection.objects.link(made)


def make_inside(deck, parent):
    everything = deck["inside"] + deck["sockets"]
    for item in deck["posts"]:
        shape, high = shape_of(item), -deck["wall"] - item["z"]
        raised(item["name"], shape, shape, high - item["depth"], high, material("post"), parent, 0.3)
    for item in deck["nuts"]:
        shape, high = shape_of(item), -deck["wall"] - item["z"]
        raised(f"Block.{item['name']}", shape, shape, high - item["depth"], high, material("post"), parent, 0.3)
    for item in deck["sockets"]:
        look = "Module socket" if item["name"].startswith("Module") else "Socket"
        shape, high = shape_of(item, 0, 1), -deck["wall"] - item["z"]
        raised(f"Room.{item['name']}", shape, shape, high - item["depth"], high, material(look), parent, 0.5)
        free = seen_of(item, everything)
        is_tall = free["height"] > free["width"]
        make_words(item["name"], free, high, parent, SOCKET_LETTERS, "dark mark", 90 if is_tall else 0)
    for item in deck["inside"]:
        shape, high = shape_of(item, 0, 1), -deck["wall"] - item["z"]
        raised(f"Inside.{item['name']}", shape, shape, high - item["depth"], high, material(item["name"]), parent, 0.4)
        words = "\n".join(textwrap.wrap(item["name"], LINE))
        free = seen_of(item, everything)
        if min(free["width"], free["height"]) > LARGE_LETTERS:
            make_words(words, free, high, parent, LARGE_LETTERS)


def group(name, left, parent=None):
    made = bpy.data.objects.new(name, None)
    made.location.x = left
    made.parent = parent
    bpy.context.collection.objects.link(made)
    return made


def make_deck(deck, picture, left):
    """The front half, which can be lifted, and the back half. Its middle is at `left`."""
    whole = group(f"Deck {deck['panel']['inches']} inch", left)
    front, back = group("Front half", 0, whole), group("Back half", 0, whole)
    for half in (front, back):
        half.location = (-deck["width"] / 2, deck["height"] / 2, 0)
    make_front(deck, front)
    make_controls(deck, front)
    make_screen(deck, picture, front)
    make_back(deck, back)
    make_inside(deck, back)
    make_wires(deck, back)
    return front


def add_light(name, place, size, power, aim):
    light = bpy.data.lights.new(name, "AREA")
    light.energy, light.size = power, size
    made = bpy.data.objects.new(name, light)
    made.location = place
    made.rotation_euler = (Vector(aim) - Vector(place)).to_track_quat("-Z", "Y").to_euler()
    bpy.context.collection.objects.link(made)


def make_table(thick):
    far = 6000
    corners = [(-far, -far, -thick), (far, -far, -thick), (far, far, -thick), (-far, far, -thick)]
    add("Table", corners, [(0, 1, 2, 3)], material("table", 0.9), None)
    add_light("Light.Window", (-420, 420, 620), 520, 6_500_000, (0, 0, 0))
    add_light("Light.Fill", (560, -260, 480), 700, 2_000_000, (0, 0, 0))
    world = bpy.data.worlds.new("Room")
    world.node_tree.nodes["Background"].inputs["Color"].default_value = (0.9, 0.93, 1, 1)
    world.node_tree.nodes["Background"].inputs["Strength"].default_value = 0.35
    bpy.context.scene.world = world


def make_camera(name, direction, aim, wide, is_flat=False):
    """Looks at `aim` from this direction, far enough away to show `wide` millimetres."""
    lens = bpy.data.cameras.new(name)
    lens.clip_end = 20000
    lens.lens = 70
    away = wide * lens.lens / lens.sensor_width
    if is_flat:
        lens.type, lens.ortho_scale = "ORTHO", wide
    made = bpy.data.objects.new(name, lens)
    made.location = Vector(aim) + Vector(direction).normalized() * away
    made.rotation_euler = (-Vector(direction)).to_track_quat("-Z", "Y").to_euler()
    bpy.context.collection.objects.link(made)
    return made


def use_graphics_card():
    wanted = bpy.context.preferences.addons["cycles"].preferences
    wanted.compute_device_type = "OPTIX"
    wanted.get_devices()
    for device in wanted.devices:
        device.use = device.type == "OPTIX"
    return any(device.use for device in wanted.devices)


def prepare():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 0.001
    scene.unit_settings.length_unit = "MILLIMETERS"
    scene.render.engine = "CYCLES"
    scene.cycles.samples = SAMPLES
    scene.cycles.seed = 1
    scene.cycles.use_denoising = True
    scene.render.resolution_x, scene.render.resolution_y = PICTURE
    scene.view_settings.view_transform = "Standard"
    # The day and how long it took would make every file different.
    for name in dir(scene.render):
        if name.startswith("use_stamp"):
            setattr(scene.render, name, False)
    try:
        scene.cycles.device = "GPU" if use_graphics_card() else "CPU"
    except TypeError:
        scene.cycles.device = "CPU"


def take(camera, file):
    scene = bpy.context.scene
    scene.camera = camera
    scene.render.filepath = str(file)
    bpy.ops.render.render(write_still=True)


def main():
    given = sys.argv[sys.argv.index("--") + 1 :]
    sizes, picture, out = (Path(name).resolve() for name in given[:3])
    wanted = given[3:]
    deck = json.loads(sizes.read_text(encoding="utf-8"))
    prepare()
    front_half = make_deck(deck, shining(picture), 0)
    modules = group("Modules", 0)
    modules.location = (-deck["width"] / 2, deck["height"] / 2, 0)
    make_modules(deck, modules)
    make_built_in_antennas(deck, modules)
    make_table(deck["thickness"] + deck["foot"]["height"])
    beside = make_sizes(deck)
    wide = deck["width"]
    cameras = {
        "front": make_camera("Camera.Front", (0, -0.001, 1), (-8, -20, 0), wide * 1.5, True),
        "above": make_camera("Camera.Above", (-0.3, -1, 1.2), (6, -28, -20), wide * 1.95),
        "behind": make_camera("Camera.Behind", (0.45, 1, 0.5), (6, 24, -14), wide * 1.9),
        "modules": make_camera("Camera.Modules", (-0.25, -1, 0.95), (20, -12, 10), wide * 2.4),
        "open": make_camera("Camera.Open", (-0.3, -1, 1.1), (0, 85, 10), wide * 2.15),
    }
    bpy.context.scene.camera = cameras["above"]
    bpy.ops.wm.save_as_mainfile(filepath=str(out / f"{sizes.stem}.blend"))
    cameras["inside"] = make_camera("Camera.Inside", (0, -0.001, 1), (-8, -20, 0), wide * 1.5, True)
    for name, camera in cameras.items():
        for things, pictures in beside.items():
            for part in things.children:
                part.hide_render = name not in pictures
        for part in modules.children:
            part.hide_render = name != "modules"
        for part in bpy.data.objects:
            is_name_inside = part.name.startswith("Words.") and part.parent and part.parent.name.startswith("Back half")
            if part.name.startswith("Wire.") or is_name_inside:
                part.hide_render = name not in ("open", "inside")
        if name == "open":
            front_half.location += Vector(LIFT)
        if name == "inside":
            for part in front_half.children:
                part.hide_render = True
        if not wanted or name in wanted:
            take(camera, out / f"{sizes.stem}-{name}.png")


main()
