"""Compare two TD control targets on the same recorded transition."""

def compare(reward, next_q, action, terminal):
    if terminal:
        return reward, reward
    return reward + 0.5 * next_q[action], reward + 0.5 * max(next_q)


def self_test():
    count = 0
    for r in range(-3, 4):
        for a in range(-3, 4):
            for b in range(-3, 4):
                for c in range(-3, 4):
                    for action in range(3):
                        for terminal in (False, True):
                            q = (a, b, c)
                            sarsa, q_learning = compare(r, q, action, terminal)
                            # Integer oracle checks each candidate without max().
                            options = [2*r + x for x in q]
                            if terminal:
                                assert sarsa == q_learning == r
                            else:
                                assert 2*sarsa == options[action]
                                assert 2*q_learning in options
                                assert all(2*q_learning >= x for x in options)
                            count += 1
    assert compare(-2, None, None, True) == (-2, -2)
    return count


if __name__ == "__main__":
    print(f"Verified {self_test()} fixtures, plus a missing terminal successor.")
    for terminal in (False, True):
        s, q = compare(-1, (6, -2, 2), 1, terminal)
        print(f"terminal={int(terminal)} SARSA={s:.1f} Q-learning={q:.1f}")
