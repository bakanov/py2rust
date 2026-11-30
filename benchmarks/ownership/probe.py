from dataclasses import dataclass
from typing import Protocol


class DistanceMap(Protocol):
    width: int
    height: int
    wrap_x: bool
    wrap_y: bool


class Point(Protocol):
    x: int
    y: int


@dataclass
class World:
    width: int
    height: int
    wrap_x: bool
    wrap_y: bool
    payload: list[int]


@dataclass
class Tile:
    x: int
    y: int


@dataclass
class Game:
    items: list[Tile]


def distance(world: DistanceMap, first: Point, second: Point) -> int:
    return world.width + world.height + first.x - second.x + first.y - second.y


def score(world: World, tile: Tile) -> int:
    return distance(world, tile, tile)


def collect(game: Game) -> list[int]:
    return [item.x + item.y for item in game.items]


def total(game: Game) -> int:
    result: int = 0
    for item in game.items:
        result = result + item.x + item.y
    return result


if __name__ == "__main__":
    world = World(100, 80, True, False, [1, 2, 3])
    tile = Tile(4, 5)
    game = Game([Tile(1, 2), Tile(3, 4), Tile(5, 6)])
    print(distance(world, tile, tile))
    print(score(world, tile))
    print(sum(collect(game)))
    print(total(game))
