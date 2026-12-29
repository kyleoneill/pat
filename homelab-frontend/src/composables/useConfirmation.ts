import { onBeforeUnmount, shallowRef } from 'vue'

export interface ConfirmationRequest {
  action: 'update' | 'delete'
  itemType: string
  itemName: string
}

export function useConfirmation() {
  const confirmation = shallowRef<ConfirmationRequest | null>(null)
  let resolveConfirmation: ((accepted: boolean) => void) | null = null

  function confirm(request: ConfirmationRequest): Promise<boolean> {
    if (resolveConfirmation) return Promise.resolve(false)
    return new Promise((resolve) => {
      resolveConfirmation = resolve
      confirmation.value = request
    })
  }

  function respond(accepted: boolean) {
    const resolve = resolveConfirmation
    resolveConfirmation = null
    confirmation.value = null
    resolve?.(accepted)
  }

  onBeforeUnmount(() => respond(false))
  return { confirmation, confirm, respond }
}
