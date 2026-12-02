class Solution(object):
    def smallestStringWithSwaps(self, s, pairs):
        n = len(s)
        parent = list(range(n))
        size = [1] * n

        def find(x):
            while parent[x] != x:
                parent[x] = parent[parent[x]]
                x = parent[x]
            return x

        for a, b in pairs:
            ra, rb = find(a), find(b)
            if ra != rb:
                if size[ra] < size[rb]:
                    ra, rb = rb, ra
                parent[rb] = ra
                size[ra] += size[rb]

        groups = {}
        for i, ch in enumerate(s):
            root = find(i)
            if root not in groups:
                groups[root] = []
            groups[root].append(ch)

        for chars in groups.values():
            chars.sort(reverse=True)

        res = [groups[find(i)].pop() for i in range(n)]
        return "".join(res)