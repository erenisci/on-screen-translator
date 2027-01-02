/** Keys drawn as keys. `small`: in a line of 16, where a cap must not push it apart. */
export function KeyCaps({ keys, small = false }: { keys: readonly string[]; small?: boolean }) {
  return (
    <span className="inline-flex items-center gap-[5px]">
      {keys.map((key, index) => (
        <kbd
          key={index}
          className={
            'rounded-[3px] bg-plate font-ui text-[12px] font-semibold text-on-plate forced-color-adjust-none ' +
            (small ? 'px-1 leading-[14px]' : 'px-[7px] leading-5')
          }
        >
          {key}
        </kbd>
      ))}
    </span>
  );
}
