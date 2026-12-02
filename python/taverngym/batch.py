"""Batched environment: many eight-player games stepped together.

Each game is a full lobby. You control the seats in `controlled` (e.g. `(0,)` for one
learner against seven scripted bots, or `range(8)` for self-play); scripted bots play the
others. A *slot* is one controlled seat of one game: slot `i` is seat `controlled[i % k]` of
game `i // k`, with `k = len(controlled)`.

    env = BatchEnv(n_games=64, seed=0, controlled=(0,), threads=8)
    obs = env.observe()
    while training:
        actions = policy(obs["features"], obs["cards"], obs["action_mask"])  # int per slot
        rewards, dones, info = env.step(actions)
        obs = env.observe()

`observe()["ready"]` says which slots must act now; actions of the other slots are ignored.
Several seats of one game can be ready at once (the recruit phase is simultaneous). The
reward is the placement reward (1st = 1, last = -1) when a seat's episode ends, plus
`illegal_penalty` for a rejected action. A game whose controlled seats have all finished
starts again with a new seed. Results do not depend on `threads`.

Scaling on many CPU cores: one `BatchEnv.step` waits for the slowest game of the batch (a game
whose seat ends its turn plays the bots' turns and all combats, which can be a hundred times
slower), so more `threads` give about 2x on 4 cores. Use `AsyncBatchEnv` below instead: several
independent shards stepped in background threads that never wait for each other (about 3.6x on
4 cores, measured).
"""

import json
import queue
from concurrent.futures import ThreadPoolExecutor

import numpy as np

from taverngym._core import N_ACTIONS, OBS_CARDS, OBS_FLOATS
from taverngym._core import BatchEnv as _BatchEnv
from taverngym._core import Game
from taverngym.observations import decode_numeric_tables


class BatchEnv:
    def __init__(self, n_games, seed=0, controlled=(0,), config=None, threads=1,
                 previous_warbands=None, include_details=False):
        config_json = json.dumps(config) if config is not None else None
        self._include_details = bool(include_details)
        self._env = _BatchEnv(int(n_games), int(seed), [int(p) for p in controlled],
                              config_json, int(threads),
                              json.dumps(previous_warbands) if previous_warbands is not None else None)

    @property
    def n_games(self):
        return self._env.n_games

    @property
    def n_slots(self):
        return self._env.n_slots

    @property
    def controlled(self):
        return tuple(self._env.controlled)

    @property
    def illegal_penalty(self):
        return self._env.illegal_penalty

    @illegal_penalty.setter
    def illegal_penalty(self, value):
        self._env.illegal_penalty = float(value)

    def teacher_actions(self):
        """The scripted bot's action for every slot (0 where not ready): imitation labels."""
        return np.frombuffer(self._env.teacher_actions(), dtype="<i8").copy()

    def slot(self, i):
        """(game index, seat) of slot `i`."""
        k = len(self.controlled)
        return i // k, self.controlled[i % k]

    def observe(self):
        """Per slot: `features` float32 [n_slots, OBS_FLOATS], `cards` int32
        [n_slots, OBS_CARDS] (card embedding indices, 0 = empty), `action_mask` bool
        [n_slots, N_ACTIONS] and `ready` bool [n_slots]."""
        f, c, m, r = self._env.observe()
        n = self.n_slots
        result = {
            "features": np.frombuffer(f, dtype="<f4").reshape(n, OBS_FLOATS).copy(),
            "cards": np.frombuffer(c, dtype="<i4").reshape(n, OBS_CARDS).copy(),
            "action_mask": np.frombuffer(m, dtype=np.uint8).reshape(n, N_ACTIONS).astype(bool),
            "ready": np.frombuffer(r, dtype=np.uint8).astype(bool),
        }
        if self._include_details:
            result["details"] = self.observe_details()
        return result

    def observe_details(self):
        """One dict of variable-length int64 tables per slot, in slot order."""
        return [decode_numeric_tables(row) for row in self._env.observe_details()]

    def step(self, actions):
        """Apply one action per slot. Returns (rewards float32 [n_slots], dones bool
        [n_slots], info) with `info["placement"]` (uint8, the final placement where done;
        0 if a simulator guard stopped the game) and `info["rejected"]` (bool)."""
        a = np.ascontiguousarray(np.asarray(actions).reshape(-1), dtype="<i8")
        if a.shape[0] != self.n_slots:
            raise ValueError(f"{a.shape[0]} actions for {self.n_slots} slots")
        rw, dn, pl, rj = self._env.step(a.tobytes())
        return (
            np.frombuffer(rw, dtype="<f4").copy(),
            np.frombuffer(dn, dtype=np.uint8).astype(bool),
            {
                "placement": np.frombuffer(pl, dtype=np.uint8).copy(),
                "rejected": np.frombuffer(rj, dtype=np.uint8).astype(bool),
            },
        )

    def save(self, i):
        """Game `i` and its episode state as JSON; `load(i, s)` restores it exactly."""
        return self._env.save(int(i))

    def load(self, i, state):
        self._env.load(int(i), state)

    def episode_index(self, i):
        return self._env.episode_index(int(i))

    def game(self, i) -> Game:
        """An independent copy of game `i` (inspect it with `view`, `state_json`...)."""
        return self._env.game(int(i))

    def debug(self, i, cmd_json: str) -> str:
        """Run a debug command (JSON, as `Game.debug`) on game `i` in place; returns JSON."""
        return self._env.debug(int(i), cmd_json)

    def info(self, i, p):
        """(turn, next opponent of seat `p` or -1, next_is_ghost) of game `i`."""
        return self._env.info(int(i), int(p))


class AsyncBatchEnv:
    """Independent `BatchEnv` shards stepped in background threads, so none waits for another.

        env = AsyncBatchEnv(n_shards=8, games_per_shard=64, controlled=(0,))
        shard, obs, last = env.next()          # whichever shard is ready first
        while training:
            actions = policy(obs)               # e.g. a GPU forward pass for this shard
            env.act(shard, actions)             # stepped and observed in the background
            shard, obs, last = env.next()       # last = (rewards, dones, info) of that step

    `last` is None for a shard's first observation. Every shard is deterministic on its own
    (its games depend only on its seed and its actions); which shard is returned first depends
    on timing, so the order of `next()` results across shards can differ between runs. The
    native `step` and `observe` release the GIL, so plain threads give real parallelism. Use
    about as many shards as cores (more than one per core keeps the learner fed).
    """

    def __init__(self, n_shards, games_per_shard, seed=0, controlled=(0,), config=None, **kwargs):
        if n_shards < 1:
            raise ValueError("n_shards must be at least 1")
        self.shards = [BatchEnv(games_per_shard, seed=seed + i * 1_000_003, controlled=controlled,
                                config=config, threads=1, **kwargs) for i in range(n_shards)]
        self._pool = ThreadPoolExecutor(max_workers=n_shards, thread_name_prefix="taverngym-shard")
        self._ready = queue.Queue()
        self._busy = set()
        for i, env in enumerate(self.shards):
            self._ready.put((i, env.observe(), None))

    def act(self, shard, actions):
        """Step `shard` with `actions` in the background; its next observation comes from `next()`."""
        if shard in self._busy:
            raise ValueError(f"shard {shard} is already stepping")
        if shard < 0 or shard >= len(self.shards):
            raise ValueError(f"no shard {shard}")
        self._busy.add(shard)
        actions = np.array(actions, dtype=np.int64, copy=True)  # the caller may reuse its buffer
        env = self.shards[shard]

        def work():
            try:
                last = env.step(actions)
                self._ready.put((shard, env.observe(), last))
            except BaseException as error:  # delivered to the caller of next()
                self._ready.put((shard, error, None))

        self._pool.submit(work)

    def next(self, timeout=None):
        """Block until some shard has an observation: returns `(shard, obs, last)`."""
        shard, obs, last = self._ready.get(timeout=timeout)
        self._busy.discard(shard)
        if isinstance(obs, BaseException):
            raise obs
        return shard, obs, last

    def close(self):
        self._pool.shutdown(wait=True, cancel_futures=True)

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.close()
