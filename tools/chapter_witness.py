"""Reconstruct concrete authored choice sequences without synthesizing route flags."""
from compile_chapters import condition, evaluate
from chapter_combo import apply


def replay_choices(score, route, overrides=None):
    """Read a recorded prefix, or follow menu-position overrides to its ending."""
    steps = score['steps']
    flags = dict(route['initial_flags'])
    selected = []
    menus = {}
    inputs = iter(route['choices'])
    cursor = 0
    stack = []
    for _ in range(len(steps) * 2):
        if cursor >= len(steps):
            return dict(route, choices=selected), menus, flags
        index = cursor
        step = steps[index]
        cursor += 1
        kind = step['kind']
        if kind == 'branch' and not condition(step, flags):
            cursor = step['false_target']
        elif kind == 'goto':
            cursor = step['target']
        elif kind == 'assign':
            flags[step['variable']] = evaluate(step['value'], flags)
        elif kind == 'combo':
            apply(flags, step['action'])
        elif kind == 'call' and 'target' in step:
            stack.append(cursor)
            cursor = step['target']
        elif kind == 'return' and stack:
            cursor = stack.pop()
        elif kind == 'choice':
            if overrides is None:
                choice = next(inputs, None)
                if choice is None:
                    return dict(route, choices=selected), menus, flags
            else:
                options = step['options']
                cancel = next((i for i,o in enumerate(options) if o.get('text_id') == 4013310), None)
                training = next((i for i,o in enumerate(options) if o.get('level_variable') and flags.get(o['level_variable'],0) < 2), None)
                fallback = cancel if cancel is not None else training if training is not None else int(options[0]['text'] == '重来')
                choice = overrides.get(index, fallback)
                if step['source']['file'] in ['seen1008.ss','seen1009.ss']:
                    choice = len(options) - 1
            selected.append(choice)
            menus[index] = choice
            flags[step['variable']] = choice
            assert len(selected) < 160, 'Reconstructed route did not leave an authored menu loop'
    raise AssertionError('Reconstructed route did not reach its ending')
