import Styles from './CheckList.module.css'
import type { Dispatch, ReactNode, SetStateAction } from 'react'

interface CheckListItem {
  id: number
  text: ReactNode
  disabled?: boolean
}

export function CheckList({
  items,
  selectedItems,
  setSelectedItems,
}: {
  items: CheckListItem[]
  selectedItems: number[]
  setSelectedItems: Dispatch<SetStateAction<number[]>>
}) {
  return (
    <div className={Styles.checkList}>
      {items.map((i) => (
        <div className={Styles.checkItem} key={i.id}>
          <input
            type={'checkbox'}
            checked={selectedItems.includes(i.id) || i.disabled}
            onChange={() =>
              setSelectedItems(
                selectedItems.includes(i.id)
                  ? selectedItems.filter((id) => id !== i.id)
                  : [...selectedItems, i.id],
              )
            }
            disabled={i.disabled}
          />
          <span>{i.text}</span>
        </div>
      ))}
    </div>
  )
}
