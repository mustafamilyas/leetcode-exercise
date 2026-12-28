function minLights(lights: number[]): number {
    const lighten = [] // [start, end]
    const n = lights.length;
    for(let i = 0; i < n; i++) {
        const distance = lights[i];
        if(distance > 0) {
            let left = Math.max(0, i - distance);
            let right = Math.min(n - 1, i + distance);
            while(lighten.length && lighten[lighten.length - 1][1] >= left) {
                const [tl, tr] = lighten.pop();
                left = Math.min(tl, left);
                right = Math.max(tr, right);
            }
            lighten.push([left, right])
        }
    }
    let lastDark = 0;
    let lamp = 0;
    for(const [start, end] of lighten) {
        lamp += Math.ceil((start - lastDark) / 3);
        lastDark = end + 1;
    }
    lamp += Math.ceil((n - lastDark) / 3);
    return lamp;
};