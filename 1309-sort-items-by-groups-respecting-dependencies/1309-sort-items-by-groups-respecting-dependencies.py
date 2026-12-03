from collections import deque

class Solution(object):
    def sortItems(self, n, m, group, beforeItems):
        
        group_id = m
        for i in range(n):
            if group[i] == -1:
                group[i] = group_id
                group_id += 1

        item_adj = [[] for _ in range(n)]
        item_indegree = [0] * n

        group_adj = [[] for _ in range(group_id)]
        group_indegree = [0] * group_id

        for curr in range(n):
            for prev in beforeItems[curr]:
                item_adj[prev].append(curr)
                item_indegree[curr] += 1

                if group[prev] != group[curr]:
                    group_adj[group[prev]].append(group[curr])
                    group_indegree[group[curr]] += 1

        def topo_sort(adj, indegree):
            order = []
            queue = deque(i for i, deg in enumerate(indegree) if deg == 0)
            while queue:
                u = queue.popleft()
                order.append(u)
                for v in adj[u]:
                    indegree[v] -= 1
                    if indegree[v] == 0:
                        queue.append(v)
            return order if len(order) == len(indegree) else []

        group_order = topo_sort(group_adj, group_indegree)
        if not group_order:
            return []

        item_order = topo_sort(item_adj, item_indegree)
        if not item_order:
            return []

        
        grouped_items = [[] for _ in range(group_id)]
        for item in item_order:
            grouped_items[group[item]].append(item)

        ans = []
        for g in group_order:
            ans.extend(grouped_items[g])

        return ans