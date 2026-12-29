function isRectangleOverlap(rec1: number[], rec2: number[]): boolean {
    const [ax1, ay1, ax2, ay2] = rec1;
    const [bx1, by1, bx2, by2] = rec2;
    return !(
        // side
        ax2 <= bx1 ||
        bx2 <= ax1 ||
        ay2 <= by1 ||
        by2 <= ay1
    )
};