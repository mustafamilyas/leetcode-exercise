function canMakeSubsequence(s: string, t: string): boolean {
    const m = s.length;
    const n = t.length;

    const pref = new Array<number>(m).fill(-1);
    let tIdx = 0;
    for (let i = 0; i < m; i++) {
        while (tIdx < n && t[tIdx] !== s[i]) {
            tIdx++;
        }
        if (tIdx === n) break;
        pref[i] = tIdx;
        tIdx++;
    }

    // Already a subsequence with 0 replacements
    if (pref[m - 1] !== -1) return true;

    const suff = new Array<number>(m).fill(-1);
    tIdx = n - 1;
    for (let i = m - 1; i >= 0; i--) {
        while (tIdx >= 0 && t[tIdx] !== s[i]) {
            tIdx--;
        }
        if (tIdx < 0) break;
        suff[i] = tIdx;
        tIdx--;
    }

    // Try replacing character at index k
    for (let k = 0; k < m; k++) {
        const l = k === 0 ? -1 : pref[k - 1];
        const r = k === m - 1 ? n : suff[k + 1];

        if ((k > 0 && l === -1) || (k < m - 1 && r === -1)) {
            continue;
        }

        if (l + 1 < r) {
            return true;
        }
    }

    return false;
}