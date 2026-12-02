"""Small terminal client for the existing Game API; no production entry is changed.

    python -m taverngym.play --season-372 --seed 1
    python -m taverngym.play --season-372 --seed 1 --auto --json
"""
import argparse
import html
import json
import re

import taverngym


def _name(card):
    return card.get("name_zh") or card.get("name") or "未知卡牌"


def _describe(card):
    name = _name(card)
    if card.get("golden"):
        name = "金色 " + name
    if card.get("type", card.get("kind")) == "minion":
        name += f" {card['atk']}/{card['hp']}"
    text = card.get("text_zh") or card.get("text") or ""
    if card.get("kind") == "hero" and isinstance(card.get("hero_power"), dict):
        power = card["hero_power"]
        text = f"护甲 {card.get('armor', 0)}；{_name(power)}：" + (power.get("text_zh") or power.get("text") or "")
    text = html.unescape(re.sub(r"<[^>]+>", "", text))
    if card.get("mission"):
        m = card["mission"]
        text += f"（使命 {m['progress']}/{m['goal']}）"
    return name + ("：" + text if text else "")


def _action_label(action, view):
    me = view["me"]
    raw = taverngym.action_name(action)
    fixed = {"EndTurn": "结束回合", "Refresh": "刷新酒馆", "Freeze": "切换冻结",
             "Upgrade": "升级酒馆", "DarkGift": "黑暗之赐", "Cancel": "取消"}
    if raw in fixed:
        return fixed[raw]
    nums = list(map(int, re.findall(r"\d+", raw)))
    kind = re.split(r"[ ({]", raw)[0]
    i = nums[0]
    if kind == "Choose":
        pending = me["pending"]
        if i == pending.get("leave"):
            return "离开时空酒馆"
        targets = pending.get("targets")
        if targets:
            target = targets[i]
            for area, cards in [("战场", me["board"]), ("酒馆", me["shop"]), ("手牌", me["hand"])]:
                for pos, card in enumerate(cards):
                    if target in (card.get("eid"), card.get("hid"), card.get("sid")):
                        return f"选择{area} {pos + 1}：{_name(card)}"
            return f"选择目标 {i + 1}"
        options = pending.get("options") or []
        if i < len(options):
            option = options[i]
            price = (f"（{option['chronum_cost']} 时空币）" if "chronum_cost" in option
                     else f"（价格 {option['price']}）" if option.get("price") is not None else "")
            return f"选择 {i + 1}：{_describe(option)}{price}"
        return f"选择 {i + 1}"
    if kind in ("Buy", "Sell", "Activate", "HeroPower"):
        zone, verb = {"Buy": ("shop", "购买"), "Sell": ("board", "出售"),
                      "Activate": ("board", "发动"), "HeroPower": ("hero_powers", "使用技能")}[kind]
        return f"{verb} {i + 1}：{_name(me[zone][i])}"
    if kind == "Play":
        return f"使用手牌 {i + 1}：{_name(me['hand'][i])}（位置 {nums[1] + 1}）"
    if kind == "Magnetize":
        return f"磁力：手牌 {i + 1} → 战场 {nums[1] + 1}"
    if kind == "Move":
        return f"移动：战场 {i + 1} → 位置 {nums[1] + 1}"
    return raw


def _show(view, write):
    me = view["me"]
    hero = _name(me["hero"]) if me["hero"] else "选择英雄"
    write(f"\n第 {view['turn']} 回合 · {hero} · 生命 {me['health']} + 护甲 {me['armor']} · 金币 {me['gold']} · 酒馆 {me['tier']} 星")
    for zone, title in [("board", "战场"), ("hand", "手牌"), ("shop", "酒馆"), ("hero_powers", "技能")]:
        write(title + "：")
        for i, card in enumerate(me[zone]):
            price = card.get("price")
            suffix = f"（价格 {price}）" if price is not None else ""
            write(f"  {i + 1}. {_describe(card)}{suffix}")
    pending = me["pending"]
    if pending and pending["kind"] == "timewarp":
        write(f"时空酒馆：剩余 {pending['chronum']} 时空币")
    for action, allowed in enumerate(view["mask"]):
        if allowed:
            write(f"  [{action}] {_action_label(action, view)}")


def run_game(seed=1, seat=0, season_372=False, automatic=False, read=input, write=print):
    config = taverngym.season_372_config() if season_372 else json.loads(taverngym.default_config_json())
    game = taverngym.Game(seed, json.dumps(config))
    steps = 0
    if not automatic:
        write("新赛季预览：部分规则仍待实战核对。" if season_372 else "基线卡池试玩。")
        write("输入动作编号；b 让电脑走一步；auto 托管到结束；q 退出。")
    while not game.is_over():
        progressed = False
        for player in range(game.num_players):
            if not game.needs_action(player):
                continue
            if not automatic and player == seat:
                view = json.loads(game.view(seat))
                _show(view, write)
                while True:
                    try:
                        answer = read("动作 > ").strip().lower()
                    except (EOFError, KeyboardInterrupt):
                        answer = "q"
                    if answer == "q":
                        write("已退出试玩。")
                        return {"completed": False, "seed": seed, "turn": game.turn, "actions": steps}
                    if answer in ("b", "auto"):
                        automatic = answer == "auto"
                        action = game.bot_action(player)
                        break
                    if answer.isdecimal() and int(answer) < len(view["mask"]) and view["mask"][int(answer)]:
                        action = int(answer)
                        break
                    write("请输入上方可用的动作编号。")
            else:
                action = game.bot_action(player)
            game.step(player, action)
            progressed = True
            steps += 1
            if steps > 200_000:
                raise RuntimeError("试玩超过动作上限，请保留 seed 并报告问题")
        if not progressed and not game.is_over():
            raise RuntimeError("对局没有可执行动作，请保留 seed 并报告问题")
    final_state = json.loads(game.state_json())
    result = {"completed": True, "seed": seed, "seat": seat, "turn": game.turn,
              "actions": steps, "placements": list(game.placements()),
              "turn_limit_end": game.turn_limit_end, "truncated_combats": game.truncated_combats,
              "truncated_recruit_contexts": final_state.get("truncated_recruit_contexts", 0),
              "stopped_reason": final_state.get("stopped_reason"),
              "pool_profile": config["pool_profile"], "source_hash": taverngym.build_info()["source_hash"]}
    result["natural_end"] = not (result["turn_limit_end"] or result["truncated_combats"]
                                 or result["truncated_recruit_contexts"] or result["stopped_reason"])
    write(f"对局结束：你的名次为 {result['placements'][seat]}；各座位名次 {result['placements']}。")
    if not result["natural_end"]:
        write("本局触发了引擎截断保护，需作为问题记录，不能当作正常完成的验证。")
    return result


def main():
    parser = argparse.ArgumentParser(description="TavernGym 终端试玩，七个脚本对手")
    parser.add_argument("--season-372", action="store_true", help="明确选择已审查的新赛季预览卡池")
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--seat", type=int, choices=range(8), default=0)
    parser.add_argument("--auto", action="store_true", help="由脚本对手完成整局")
    parser.add_argument("--json", action="store_true", help="与 --auto 一起使用，仅输出验收汇总")
    args = parser.parse_args()
    if args.json and not args.auto:
        parser.error("--json 需要 --auto")
    if not 0 <= args.seed < 2**64:
        parser.error("seed 必须是 0 到 2**64-1 的整数")
    result = run_game(args.seed, args.seat, args.season_372, args.auto,
                      write=(lambda _: None) if args.json else print)
    if args.json:
        print(json.dumps(result, ensure_ascii=False))
    if result["completed"] and not result["natural_end"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
