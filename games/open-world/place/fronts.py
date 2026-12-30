"""What is screwed, stuck and left on a shop's front, and the notices posted inside: one piece for each lot, over its building."""

import math, random
from core import *
from props import bill

MATERIALS["soot"] = ((0.085, 0.072, 0.060), 0.95, 0, 0)  # what rain leaves on a wall
GLASS = 0.032  # just in front of a window's frame
PIER = -0.068  # the face of the posts at both ends of a front


def sheet(m, x, z, w, h, ground, words, ink="dark", font="plain", y=GLASS, tilt=0, fill=0.72):
    """A sheet of paper or a plate, its foot's middle at x, z."""
    with m.turned((0, tilt, 0), (x, y, z)):
        m.quad(-w / 2, w / 2, 0, h, 0, ground)
        words.count("\n") + 1
        m.text(words, (0, -0.003, h * (1 - fill) / 2), h * fill, ink, font, 0, wide=w * 0.86)


def hours(m, x, z, first, second, sunday, ground="paper"):
    m.quad(x - 0.13, x + 0.13, z, z + 0.34, GLASS, "sign red")
    m.quad(x - 0.118, x + 0.118, z + 0.012, z + 0.262, GLASS - 0.002, ground)
    m.text("HOURS", (x, GLASS - 0.003, z + 0.278), 0.042, "white a", "poster", 0)
    for k, row in enumerate((first, second, sunday)):
        m.text(row, (x, GLASS - 0.004, z + 0.19 - k * 0.075), 0.034, "dark", "plain", 0, wide=0.21)


def stickers(m, x, z, seed=1, ebt=False):
    """At a door's height of eye: the cards taken, the camera, no smoking."""
    pick = random.Random(seed)
    y = GLASS - 0.001
    for k, (ground, band) in enumerate(
        (("white a", "sign blue"), ("sign red", "orange"), ("white a", "orange"), ("sky blue", "white a"))
    ):
        a, b = x - 0.1 + (k % 2) * 0.105, z + (k // 2) * 0.075
        m.quad(a, a + 0.092, b, b + 0.062, y, ground)
        m.quad(a + 0.01, a + 0.082, b + 0.012, b + 0.03, y - 0.001, band)
    m.quad(x - 0.1, x + 0.097, z + 0.165, z + 0.30, y, "yellow")
    m.text("24 HR VIDEO\nSURVEILLANCE", (x, y - 0.002, z + 0.185), 0.09, "black", "poster", 0, wide=0.17)
    if ebt:
        m.quad(x - 0.1, x + 0.097, z + 0.315, z + 0.41, y, "sign green")
        m.text("WE ACCEPT EBT", (x, y - 0.002, z + 0.335), 0.05, "white a", "poster", 0, wide=0.17)
    m.cyl(0.055, 0.001, (x + pick.uniform(-0.02, 0.02), y - 0.001, z - 0.085), "white a", axis="y", sides=18)
    m.tube(
        [
            (x + 0.05 * math.cos(a), y - 0.003, z - 0.085 + 0.05 * math.sin(a))
            for a in (math.tau * k / 16 for k in range(17))
        ],
        0.006,
        "sign red",
        4,
    )
    m.tube([(x - 0.035, y - 0.003, z - 0.05), (x + 0.035, y - 0.003, z - 0.12)], 0.006, "sign red", 4)


def grade(m, x, z, score="96", y=GLASS):
    """The sheet of the last health inspection: its letter is read from the street."""
    m.quad(x - 0.125, x + 0.125, z, z + 0.33, y, "white a")
    m.quad(x - 0.115, x + 0.115, z + 0.275, z + 0.318, y - 0.002, "navy")
    m.text("FOOD SERVICE INSPECTION", (x, y - 0.003, z + 0.288), 0.018, "white a", "plain", 0, wide=0.21)
    m.text("A", (x - 0.045, y - 0.003, z + 0.1), 0.145, "navy", "slab", 0)
    m.text(score, (x + 0.06, y - 0.003, z + 0.13), 0.07, "dark", "plain", 0)
    m.quad(x - 0.1, x + 0.1, z + 0.075, z + 0.078, y - 0.002, "dark")
    for k in range(3):
        m.quad(
            x - 0.1, x + 0.1 - k * 0.03, z + 0.05 - k * 0.016, z + 0.055 - k * 0.016, y - 0.002, "grey cloth"
        )


def number(m, x, z, digits, ink="cream", high=0.15, y=0.0):
    m.text(digits, (x, y - 0.008, z), high, ink, "plain", 0.014)


def key_box(m, x, z=1.55, y=PIER):
    m.box((0.13, 0.07, 0.17), (x, y - 0.035, z), "dark")
    m.box((0.10, 0.012, 0.13), (x, y - 0.075, z + 0.02), "steel")
    m.cyl(0.014, 0.012, (x + 0.02, y - 0.082, z + 0.085), "black", axis="y", sides=8)


def hose_bib(m, x, z=0.42, y=PIER):
    m.cyl(0.03, 0.008, (x, y - 0.004, z), "steel", axis="y", sides=10)
    m.tube([(x, y, z), (x, y - 0.09, z), (x, y - 0.105, z - 0.05)], 0.014, "brass", 6)
    m.tube([(x, y - 0.05, z), (x, y - 0.05, z + 0.045)], 0.007, "brass", 5)
    m.cyl(0.026, 0.008, (x, y - 0.05, z + 0.045), "sign red", sides=8)


def camera(m, x, z, y=PIER, aim=20):
    """A bullet of a camera on its bracket, its cable up the wall."""
    m.box((0.09, 0.03, 0.09), (x, y - 0.015, z - 0.045), "white a")
    m.tube([(x, y - 0.02, z), (x, y - 0.1, z)], 0.012, "white a", 5)
    with m.turned((14, 0, aim), (x, y - 0.12, z)):
        m.box((0.07, 0.2, 0.075), (0, -0.08, -0.04), "white a")
        m.cyl(0.027, 0.012, (0, -0.185, 0), "black", axis="y", sides=10)
        m.box((0.085, 0.24, 0.01), (0, -0.09, 0.038), "white a")


def dome(m, x, z, y=PIER):
    m.cyl(0.075, 0.05, (x, y - 0.09, z), "white a", sides=16)
    m.ball(0.058, (x, y - 0.09, z), "glass", 0.9, 12)
    m.box((0.05, 0.1, 0.03), (x, y - 0.04, z + 0.03), "white a")


def alarm(m, x, z, y=-0.004):
    m.box((0.24, 0.08, 0.28), (x, y - 0.04, z), "white a")
    m.quad(x - 0.1, x + 0.1, z + 0.04, z + 0.12, y - 0.082, "sign blue")
    for k in range(3):
        m.quad(x - 0.08, x + 0.08, z + 0.17 + k * 0.025, z + 0.18 + k * 0.025, y - 0.082, "dark")
    m.ball(0.03, (x, y - 0.05, z - 0.01), "sign red", 0.9, 8)


def conduit(m, x, z0, z1, y=-0.03, over=0.0):
    """The grey pipe that feeds a sign, up the wall and into it."""
    m.tube([(x, y, z0), (x, y, z1), (x + over, y, z1)], 0.013, "steel", 5)
    m.box((0.11, 0.07, 0.14), (x, y, (z0 + z1) / 2), "steel")
    for z in (z0 + 0.12, z1 - 0.1):
        m.box((0.06, 0.02, 0.02), (x, y + 0.015, z), "steel")


def goosenecks(m, xs, z, out=0.62, paint="black"):
    """Lamps on bent arms over a sign."""
    for x in xs:
        m.cyl(0.05, 0.02, (x, -0.01, z), paint, axis="y", sides=10)
        m.tube(
            [
                (x, -0.02, z),
                (x, -out * 0.35, z + 0.16),
                (x, -out * 0.75, z + 0.2),
                (x, -out, z + 0.08),
                (x, -out, z - 0.02),
            ],
            0.016,
            paint,
            6,
        )
        m.lathe(
            [(0.035, 0.02), (0.05, -0.03), (0.15, -0.12), (0.155, -0.135), (0.13, -0.12), (0.03, -0.04)],
            (x, -out, z),
            paint,
            16,
        )
        m.ball(0.045, (x, -out, z - 0.1), "white a", 1, 8)


def stain(m, x, z, long, wide=0.16, seed=1, paint="soot", y=-0.003):
    """What water leaves under a sill or a cooler: a few streaks, thinner as they go down."""
    pick = random.Random(seed)
    for k in range(5):
        a = x + pick.uniform(-wide, wide)
        l = long * pick.uniform(0.4, 1)
        w = pick.uniform(0.012, 0.035)
        m.add(
            [(a - w, y, z), (a + w, y, z), (a + w * 0.2, y, z - l), (a - w * 0.3, y, z - l)],
            [(3, 2, 1, 0)],
            paint,
        )


def sills(m, xs, z, seed=1, paint="soot"):
    for k, x in enumerate(xs):
        stain(m, x - 0.5, z, 0.5, 0.05, seed + k, paint)
        stain(m, x + 0.5, z, 0.65, 0.05, seed + 9 + k, paint)


def crates(m, x, y, n=3, seed=1, paint="navy"):
    pick = random.Random(seed)
    for k in range(n):
        with m.turned((0, 0, pick.uniform(-9, 9)), (x, y, 0.03 + k * 0.29)):
            for s in (-1, 1):
                m.box((0.33, 0.015, 0.27), (0, s * 0.16, 0), paint)
                m.box((0.015, 0.33, 0.27), (s * 0.16, 0, 0), paint)
                for q in (-1, 0, 1):
                    m.box((0.05, 0.017, 0.1), (q * 0.09, s * 0.161, 0.1), "black")
                for q in (-1, 0, 1):
                    m.box((0.017, 0.05, 0.1), (s * 0.161, q * 0.09, 0.1), "black")
            m.flat(-0.16, 0.16, -0.16, 0.16, 0.02, paint)
    m.solid(x - 0.17, x + 0.17, y - 0.17, y + 0.17, 0, 0.3 * n)


def folded_gate(m, x, z1=2.4, y=-0.13, side=1):
    """A scissor gate, drawn aside for the day against its post."""
    for k in range(6):
        a = x + side * k * 0.045
        m.box((0.014, 0.02, z1 - 0.04), (a, y - 0.03 * (k % 2), 0.04), "iron")
    for k in range(9):
        z = 0.12 + k * (z1 - 0.3) / 8
        m.tube([(x, y - 0.02, z), (x + side * 0.225, y - 0.02, z + 0.16)], 0.007, "iron", 4)
        m.tube([(x + side * 0.225, y - 0.035, z), (x, y - 0.035, z + 0.16)], 0.007, "iron", 4)
    m.box((0.06, 0.05, 0.09), (x + side * 0.24, y - 0.03, 1.05), "brass")


def mail_box(m, x, z=1.2, y=PIER, paint="black"):
    m.box((0.30, 0.10, 0.20), (x, y - 0.05, z), paint)
    m.box((0.31, 0.115, 0.03), (x, y - 0.055, z + 0.19), paint)
    m.quad(x - 0.1, x + 0.1, z + 0.1, z + 0.118, y - 0.102, "brass")
    m.box((0.2, 0.03, 0.24), (x + 0.02, y - 0.07, z + 0.1), "paper")


def outlet(m, x, z=0.38, y=PIER):
    m.box((0.09, 0.05, 0.13), (x, y - 0.025, z), "steel")
    m.box((0.1, 0.012, 0.05), (x, y - 0.055, z + 0.075), "steel")


def extinguisher_inlet(m, x, z=0.75, y=-0.02):
    """Where the firemen plug in: two capped mouths, and their plate."""
    m.cyl(0.16, 0.02, (x, y - 0.01, z), "brass", axis="y", sides=20)
    for s in (-1, 1):
        m.cyl(0.055, 0.16, (x + s * 0.085, y - 0.1, z), "brass", axis="y", sides=12)
        m.cyl(0.062, 0.04, (x + s * 0.085, y - 0.19, z), "sign red", axis="y", sides=10)
    sheet(m, x, z + 0.24, 0.3, 0.14, "sign red", "FIRE DEPT\nCONNECTION", "white a", y=y - 0.004)


def can(m, x, y):
    m.cyl(0.13, 0.2, (x, y, 0.02), "sign red", sides=14)
    m.cyl(0.115, 0.005, (x, y, 0.2), "tan c", sides=12)
    for a, b in ((0.03, 0.05), (-0.05, 0.02), (0.0, -0.06), (0.06, -0.03)):
        m.tube([(x + a, y + b, 0.2), (x + a * 1.5, y + b * 1.4, 0.235)], 0.004, "white a", 4)


def notice(m, side, at, t, z, ground, words, ink="dark", w=0.30, h=0.40):
    bill(m, side, at, t, z, w, h, ground, words, ink, "plain")


HOTLINE = "HUMAN TRAFFICKING\nHOTLINE\nCALL 1-888-373-7888\nLLAME AHORA\nCONFIDENTIAL"


# ------------------------------------------------ the west side
def corner(m):
    hours(m, -0.66, 1.42, "MON-THU  7AM-11PM", "FRI-SAT  7AM-12AM", "SUNDAY  8AM-10PM")
    stickers(m, 1.14, 1.12, 1, ebt=True)
    grade(m, 1.16, 1.68, "91")
    number(m, 0.25, 2.69, "118", "cream")
    key_box(m, 3.8)
    hose_bib(m, -3.8)
    dome(m, 3.8, 2.72)
    camera(m, -3.8, 2.66, aim=-30)
    folded_gate(m, 0.88, side=1)
    folded_gate(m, -0.38, side=-1)
    sheet(m, -0.66, 1.0, 0.3, 0.3, "paper", "NO\nLOITERING", "sign red")
    sheet(m, 3.2, 2.1, 0.56, 0.36, "yellow", "MONEY ORDERS\nBILL PAY", "black", "poster")
    alarm(m, 3.55, 5.0)
    conduit(m, 3.86, 3.74, 6.2, over=-0.0)
    stain(m, -0.9, 7.4, 1.5, 0.3, 3)
    stain(m, 0.9, 7.4, 1.2, 0.3, 4)
    sills(m, (-2.7, -0.9, 0.9, 2.7), 4.3, 5)
    crates(m, 3.35, -0.45, 3, 2, "sign red")
    can(m, -0.75, -0.5)
    notice(
        m,
        "e",
        3.69,
        1.0,
        1.5,
        "white a",
        "SALE OF TOBACCO\nTO PERSONS\nUNDER 21\nIS PROHIBITED\nBY LAW",
        "sign red",
    )
    notice(m, "e", 3.69, 1.45, 1.5, "yellow", "WE ID\nUNDER 40\nNO ID NO SALE")
    notice(m, "e", 3.69, 1.9, 1.5, "paper", "NO CREDIT\nNO REFUNDS\nNO BILLS\nOVER $20")


def diner(m):
    stickers(m, 1.2, 1.3, 2)
    hours(m, 1.2, 1.78, "OPEN 24 HOURS", "7 DAYS A WEEK", "CLOSED DEC 25")
    grade(m, 2.92, 1.62, "98")
    sheet(m, 2.92, 1.24, 0.28, 0.3, "paper", "PLEASE WAIT\nTO BE SEATED", "sign red")
    sheet(m, 3.3, 1.5, 0.3, 0.4, "paper", "NOW\nHIRING\nCOOKS &\nSERVERS", "navy")
    number(m, 2.05, 2.62, "142", "sign red", 0.16, -0.06)
    crates(m, 6.6, -0.5, 2, 5, "leaf dark")
    can(m, 1.1, -0.55)
    notice(m, "n", 8.99, 3.0, 1.45, "white a", "CHOKING\nSTAND BEHIND\nTHE PERSON\nCALL 911", "sign red")
    notice(m, "n", 8.99, 5.2, 1.45, "paper", "PLEASE TELL US\nABOUT ANY\nFOOD ALLERGY")


def records(m):
    hours(m, 0.38, 1.46, "TUE-SAT  11AM-8PM", "SUNDAY  12-6PM", "CLOSED MONDAY")
    stickers(m, 2.18, 1.14, 3)
    number(m, 1.3, 2.69, "204")
    sheet(m, 2.2, 1.6, 0.28, 0.24, "paper", "PLEASE CHECK\nBAGS AT\nCOUNTER", "dark")
    sheet(m, 0.36, 1.12, 0.24, 0.28, "strawberry", "LIVE HERE\nSATURDAY\n8 PM", "cream", tilt=-2)
    mail_box(m, 3.8)
    hose_bib(m, -3.8)
    key_box(m, -3.8)
    goosenecks(m, (-2.7, -0.9, 0.9, 2.7), 4.02)
    conduit(m, -3.78, 3.76, 9.0)
    sheet(m, 0, 7.75, 0.95, 0.62, "white a", "FOR LEASE\n555-0142", "sign red", "poster", y=0.02)
    stain(m, 2.55, 4.3, 0.5, 0.3, 7)
    sills(m, (-2.55, 0), 4.3, 8)
    sills(m, (-2.55, 0, 2.55), 7.4, 12)
    notice(m, "w", -3.69, 1.1, 1.55, "paper", "45s 50 CENTS\nCDs 3 FOR $10\nTAPES $1\nVHS $2", "navy")
    notice(m, "e", 3.69, 1.0, 1.55, "yellow", "ALL SALES\nFINAL ON\nUSED VINYL")


def laundry(m):
    hours(m, 0.66, 1.44, "MON-SAT  6AM-11PM", "SUNDAY  7AM-10PM", "LAST WASH  9:30PM")
    stickers(m, 2.52, 1.12, 4)
    number(m, 1.6, 2.69, "210", "navy")
    folded_gate(m, 2.28, side=1)
    folded_gate(m, 0.92, side=-1)
    sheet(m, -2.2, 2.0, 1.3, 0.3, "white a", "WASH - DRY - FOLD", "sign blue", "poster")
    sheet(m, 3.0, 1.95, 0.7, 0.34, "yellow", "LAVANDERIA", "sign red", "poster")
    outlet(m, -3.8)
    key_box(m, 3.8)
    dome(m, -3.8, 2.72)
    goosenecks(m, (-2.6, 0, 2.6), 4.02, paint="navy")
    conduit(m, 3.8, 3.76, 9.4)
    sills(m, (-2.6, 0, 2.6), 4.3, 21)
    sills(m, (-2.6, 0, 2.6), 7.4, 26)
    bill(
        m,
        "e",
        3.69,
        2.05,
        2.28,
        1.3,
        0.6,
        "sign blue",
        "SINGLE  2.50\nDOUBLE  3.75\nTRIPLE  5.00\nJUMBO  7.25\nDRY 25c / 6 MIN",
        "white a",
    )
    notice(m, "e", 3.69, 4.5, 1.55, "paper", "NOT RESPONSIBLE\nFOR ITEMS LEFT\nUNATTENDED")
    notice(
        m,
        "w",
        -3.69,
        1.1,
        1.5,
        "paper",
        "DO NOT SIT ON\nTHE MACHINES\nNO SENTARSE EN\nLAS MAQUINAS",
        "sign red",
        w=0.4,
    )


def pawn(m):
    hours(m, 0.40, 1.42, "MON-FRI  9AM-6PM", "SATURDAY  9AM-4PM", "CLOSED SUNDAY")
    stickers(m, 2.06, 1.2, 5)
    number(m, 1.25, 2.69, "216", "cream")
    sheet(m, -0.12, 2.02, 0.9, 0.34, "yellow", "WE BUY GOLD", "black", "poster")
    sheet(m, 0.42, 1.06, 0.24, 0.24, "paper", "RING BELL\nTO ENTER", "sign red")
    dome(m, -3.8, 2.72)
    dome(m, 3.8, 2.72)
    alarm(m, -3.4, 4.6)
    key_box(m, 3.8)
    hose_bib(m, -3.8)
    goosenecks(m, (-2.6, 0, 2.6), 4.02)
    conduit(m, 3.78, 3.76, 6.2)
    sills(m, (-2.6, 0, 2.6), 4.3, 31)
    folded_gate(m, 1.88, side=1)
    notice(m, "w", -3.69, 1.0, 1.55, "white a", "PAWN TICKETS\nMUST BE SHOWN\nTO REDEEM\n30 DAY TERM")
    notice(m, "w", -3.69, 1.45, 1.55, "paper", "HANDGUNS\nMUST BE 21\nPHOTO ID\nREQUIRED", "sign red")
    notice(m, "w", -3.69, 1.9, 1.55, "wood pale", "FEDERAL\nFIREARMS\nLICENSE")
    notice(m, "w", -3.69, 2.35, 1.55, "paper", "YOU ARE\nBEING\nRECORDED")


def wings(m):
    stickers(m, 1.42, 1.3, 6)
    y = -0.012
    for x, z, w, h, g, t, i in (
        (-3.2, 1.35, 0.42, 0.56, "white a", "10 PC\nCOMBO\n12.99", "sign red"),
        (-3.2, 2.0, 0.42, 0.3, "sign red", "CASH\nOR CARD", "white a"),
    ):
        sheet(m, x, z, w, h, g, t, i, "poster", y=y)
    grade(m, 1.42, 1.78, "94", y=y)
    hours(m, 3.2, 1.5, "MON-THU  11AM-10PM", "FRI-SAT  11AM-2AM", "SUNDAY  12-9PM")
    number(m, 2.3, 2.66, "230", "sign red", 0.16)
    dome(m, 3.3, 3.4, y=0)
    outlet(m, -3.35, y=0)
    conduit(m, -3.35, 0.6, 4.2, y=-0.02)
    crates(m, 3.2, -0.42, 2, 8, "yellow")
    stain(m, -3.0, 4.2, 0.8, 0.3, 9)
    notice(
        m, "w", -3.19, 1.2, 1.5, "paper", "ALL FLATS\nADD 1.50\nEXTRA RANCH\n.75", "sign red", w=0.36, h=0.42
    )
    notice(m, "w", -3.19, 1.7, 1.5, "white a", "PLEASE CHECK\nYOUR ORDER\nBEFORE YOU\nLEAVE")


def club(m):
    y = -0.012
    number(m, 6.9, 2.5, "100", "brass", 0.2, y)
    sheet(
        m,
        6.9,
        1.3,
        0.5,
        0.72,
        "black",
        "MUST BE 21\nVALID ID REQUIRED\nNO CAMERAS\nNO WEAPONS\nNO RE-ENTRY",
        "brass",
        y=y,
    )
    extinguisher_inlet(m, -7.3)
    key_box(m, -7.3, 1.6, y=0)
    dome(m, -7.5, 3.2, y=0)
    dome(m, 7.5, 3.2, y=0)
    conduit(m, 7.8, 0.5, 7.4, y=-0.03)
    outlet(m, 7.4, y=0)
    for x in (-6.2, 6.2):
        m.box((0.16, 0.1, 0.42), (x, -0.05, 3.3), "brass")
        m.cyl(0.06, 0.3, (x, -0.13, 3.36), "white a", sides=12)
    for x in (-6.6, -4.4, 4.6, 6.8):
        stain(m, x, 7.5, 1.4, 0.35, int(40 + x), "plum mortar")
    notice(m, "e", 2.39, 0.9, 1.45, "white a", HOTLINE, "sign blue", 0.34, 0.44)
    notice(
        m,
        "e",
        2.39,
        2.55,
        1.45,
        "paper",
        "MAXIMUM\nOCCUPANCY\n148 PERSONS\nBY ORDER OF THE\nFIRE MARSHAL",
        "sign red",
    )
    notice(m, "w", -2.39, 0.9, 1.45, "paper", "NO SMOKING\nWITHIN 25 FEET\nOF THE DOOR", "sign red")
    bill(m, "w", -2.39, 2.5, 1.45, 0.3, 0.4, "white a", "A\n90", "navy", "slab")


# ------------------------------------------------ the east side
def shop(m):
    hours(m, 0.02, 1.44, "OPEN 7 DAYS", "MON-SAT  6AM-11PM", "SUNDAY  7AM-10PM")
    stickers(m, 1.74, 1.14, 11, ebt=True)
    grade(m, 1.76, 1.66, "97")
    number(m, 0.85, 2.69, "207", "strawberry")
    for x, z, w, h, g, t, i in (
        (-3.2, 0.68, 0.72, 0.5, "sign red", "HOT COFFEE\n99c", "white a"),
        (-2.3, 0.68, 0.72, 0.5, "white a", "2 LITER\n2 FOR $4", "sign blue"),
        (-1.3, 0.68, 0.72, 0.5, "yellow", "LOTTERY\nSOLD HERE", "sign green"),
        (2.5, 0.68, 0.62, 0.5, "white a", "ICE 10 LB\n2.99", "sign blue"),
        (3.3, 0.68, 0.6, 0.5, "sign red", "ATM\nINSIDE", "white a"),
    ):
        sheet(m, x, z, w, h, g, t, i, "poster")
    sheet(m, 0.0, 1.04, 0.26, 0.3, "paper", "RESTROOMS FOR\nCUSTOMERS\nONLY", "sign blue")
    dome(m, -4.0, 2.9, y=0)
    dome(m, 4.0, 2.9, y=0)
    hose_bib(m, 4.0, y=0)
    key_box(m, 4.0, y=0)
    outlet(m, -4.0, y=0)
    crates(m, 3.6, -0.42, 4, 13, "sky blue")
    can(m, 1.75, -0.5)
    notice(m, "e", 3.89, 1.05, 1.6, "white a", "WE ID\nUNDER 40", "sign red")
    notice(m, "e", 3.89, 1.5, 1.6, "paper", "NO TOBACCO\nSALES TO\nPERSONS\nUNDER 21")
    notice(m, "w", -3.89, 1.4, 1.6, "white a", HOTLINE, "sign blue", 0.34, 0.44)


def garage(m):
    hours(m, 9.3, 1.5, "MON-FRI  8AM-6PM", "SATURDAY  8AM-2PM", "CLOSED SUNDAY")
    m.box((0.34, 0.02, 0.5), (9.3, 0.02, 1.42), "white a")
    stickers(m, 11.2, 1.4, 14)
    number(m, 10.2, 2.7, "215", "white a", 0.2)
    y = -0.012
    sheet(
        m,
        -3.05,
        1.3,
        0.92,
        1.1,
        "white a",
        "FLATS FIXED\nBRAKES\nALIGNMENT\nOIL CHANGE\nA/C SERVICE",
        "sign blue",
        "poster",
        y=y,
    )
    sheet(
        m,
        3.05,
        1.3,
        0.92,
        1.1,
        "yellow",
        "NEW & USED\nTIRES\nLLANTAS\nNUEVAS Y\nUSADAS",
        "black",
        "poster",
        y=y,
    )
    sheet(
        m,
        9.1,
        2.0 + 0.55,
        0.95,
        0.62,
        "sign green",
        "STATE CERTIFIED\nEMISSIONS\nINSPECTION",
        "white a",
        "poster",
        y=y,
    )
    sheet(
        m, -9.1, 1.5, 0.8, 0.5, "white a", "CUSTOMERS NOT\nALLOWED IN\nSHOP AREA", "sign red", "poster", y=y
    )
    hose_bib(m, -11.75, y=0)
    key_box(m, 11.7, y=0)
    dome(m, 11.8, 3.3, y=0)
    dome(m, -11.8, 3.3, y=0)
    conduit(m, -11.85, 0.5, 5.0)
    alarm(m, 11.4, 4.2)


def motel(m):
    """The blind end of the motel, on the lane: what a wall without windows ends up wearing."""
    with m.turned((0, 0, 90), (12.05, 17.0, 0)):
        y = -0.03
        m.quad(-3.9, 3.9, 0, 0.5, y, "soot")
        sheet(
            m,
            -2.2,
            1.7,
            0.9,
            0.6,
            "white a",
            "GUEST PARKING\nONLY\nTOW AWAY ZONE",
            "sign red",
            "poster",
            y=y - 0.01,
        )
        sheet(
            m, 2.6, 1.8, 0.6, 0.4, "white a", "NO DUMPING\nSMILE, YOU ARE\nON CAMERA", "sign blue", y=y - 0.01
        )
        camera(m, 3.3, 3.2, y=y, aim=30)
        for x in (-3.8, 3.8):
            m.tube([(x, y - 0.07, 6), (x, y - 0.07, 0.25), (x, y - 0.3, 0.08)], 0.05, "white a", 8)
            for z in (1.2, 3.2, 5.2):
                m.box((0.16, 0.04, 0.03), (x, y - 0.02, z), "steel")
        for k in range(4):
            m.box((0.28, 0.16, 0.42), (0.1 + k * 0.4, y - 0.08, 1.35), "steel")
            m.cyl(0.1, 0.06, (0.1 + k * 0.4, y - 0.19, 1.62), "glass", axis="y", sides=12)
            m.tube([(0.1 + k * 0.4, y - 0.06, 1.77), (0.1 + k * 0.4, y - 0.06, 2.6)], 0.02, "steel", 5)
        m.box((1.7, 0.12, 0.1), (0.7, y - 0.06, 2.6), "steel")
        m.tube([(1.5, y - 0.06, 2.65), (1.5, y - 0.06, 6.3)], 0.035, "steel", 6)
        m.quad(-1.6, -0.5, 2.6, 3.9, y - 0.003, "pale pink")
        stain(m, -3.0, 5.9, 2.2, 0.5, 3, y=y - 0.004)
        stain(m, 2.6, 5.9, 1.6, 0.7, 4, y=y - 0.004)
        m.box((0.34, 0.16, 0.2), (0, y - 0.08, 4.4), "dark")
        m.quad(-0.14, 0.14, 4.42, 4.56, y - 0.165, "white a")


def flyers(m):
    """What a wooden pole wears at the height of a hand: paper, tape, rusted staples. Its front is towards -y."""
    pick = random.Random(6)
    r = 0.17
    for a, z, w, h, g, t, i in (
        (-20, 1.35, 0.2, 0.27, "paper", "LOST DOG\nBROWN\nREWARD\n555-0181", "dark"),
        (25, 1.62, 0.2, 0.26, "yellow", "WE BUY\nHOUSES\nCASH\n555-0126", "dark"),
        (70, 1.3, 0.2, 0.26, "strawberry", "YARD SALE\nSATURDAY\n8 AM", "dark"),
        (160, 1.5, 0.2, 0.27, "paper", "ROOM FOR\nRENT\n$600", "navy"),
        (-80, 1.7, 0.2, 0.2, "sky blue", "GUITAR\nLESSONS", "dark"),
        (200, 1.15, 0.2, 0.26, "newsprint", "BLOCK PARTY\nLEDGER ST\nJULY 4", "dark"),
    ):
        with m.turned((0, 0, a)):
            sheet(m, 0, z, w, h, g, t, i, y=-r, tilt=pick.uniform(-4, 4))
    for _ in range(70):
        a = pick.uniform(0, math.tau)
        z = pick.uniform(1.0, 2.15)
        q = r - 0.012
        m.box((0.012, 0.012, 0.003), (q * math.cos(a), q * math.sin(a), z), "rust")


def add_to(T):
    for f in (corner, diner, records, laundry, pawn, wings, club, shop, garage, motel):
        T["st_front_" + f.__name__] = (f, (), {})
    T["st_flyers"] = (flyers, (), {})
