"""Every piece of the place, by its name: what builds it, and with which arguments."""

import buildings
import cars
import city
import club
import fronts
import lane
import motel
import props
import rail
import road
import street
import trees
import usa
import woods
import yard


def pieces():
    """A builder, its arguments and its named arguments for each piece."""
    table = dict(props.PROPS)
    for name, (kind, w, h, paint) in props.DOORS.items():
        table[name + "_leaf"] = (props.door_leaf, (kind, w, h, paint), {})
    for name, build in dict(
        st_records=buildings.records,
        st_laundry=buildings.laundry,
        st_pawn=buildings.pawn,
        st_wings=buildings.wings,
        st_corner=buildings.corner,
        st_diner=buildings.diner,
        st_garage=buildings.garage,
        st_shop=buildings.gelato,
        st_motel=motel.motel,
        st_guests=motel.guests,
        st_ground=street.ground,
    ).items():
        table[name] = (build, (), {})
    table["st_club"] = (buildings.club, (street.club_outside,), {})
    for module in (cars, trees, city, usa, club, rail, lane, road, fronts, woods):
        module.add_to(table)
    for name, make in yard.pieces():
        table[name] = (made_whole, (make,), {})
    return table


def made_whole(m, make):
    """A piece of the yard, which makes its objects itself."""
    m.extra.extend(make())
