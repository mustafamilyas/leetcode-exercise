const DIR = [[0, 1], [1, 0], [0, -1], [-1, 0]]
function findFarmland(land: number[][]): number[][] {
    const m = land.length;
    const n = land[0].length;
    const visited = Array.from({ length: m }, () => new Array(n).fill(false));
    const result = [];

    function flood(ri: number, x: number, y: number) {
        if(x < 0 || y < 0 || x >= m || y >= n || visited[x][y] || land[x][y] == 0) return;
        visited[x][y] = true;
        result[ri][2] = Math.max(result[ri][2], x)
        result[ri][3] = Math.max(result[ri][3], y)
        for (const [dx, dy] of DIR) {
            flood(ri, x + dx, y + dy);
        }
    }
    for(let i = 0; i < m; i++) {
        for(let k = 0; k < n; k++) {
            if(!visited[i][k] && land[i][k] == 1) {
                result.push([i, k, i, k]);
                flood(result.length - 1, i, k);
            }
        }
    }
    return result;
};