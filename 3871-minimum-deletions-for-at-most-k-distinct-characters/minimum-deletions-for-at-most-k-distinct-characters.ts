function minDeletion(s: string, k: number): number {
    const counter = Array.from({ length: 26 }, () => 0);
    for(let i = 0; i < s.length; i++) {
        const index = s.charCodeAt(i) - 97;
        counter[index]++;
    }
    counter.sort((a, b) => b - a);
    let deletion = 0;
    for(let i = k; i < counter.length; i++) {
        deletion += counter[i]
    }
    return deletion;
};