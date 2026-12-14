export function debounced<T>(getValue: () => T, delay = 150) {
    let value = $state(getValue());

    $effect(() => {
        const next = getValue();

        const timer = setTimeout(() => {
            value = next;
        }, delay);

        return () => clearTimeout(timer);
    });

    return {
        get current() {
            return value;
        },
    };
}
