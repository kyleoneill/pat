// jsdom exposes dialog elements but does not implement their native open/close methods.
export function stubDialogs() {
  const prototype = HTMLDialogElement.prototype
  const previous = {
    showModal: Object.getOwnPropertyDescriptor(prototype, 'showModal'),
    close: Object.getOwnPropertyDescriptor(prototype, 'close')
  }
  Object.defineProperties(prototype, {
    showModal: {
      configurable: true,
      value(this: HTMLDialogElement) {
        this.open = true
      }
    },
    close: {
      configurable: true,
      value(this: HTMLDialogElement) {
        this.open = false
      }
    }
  })
  return () => {
    for (const method of ['showModal', 'close'] as const) {
      const descriptor = previous[method]
      if (descriptor) Object.defineProperty(prototype, method, descriptor)
      else Reflect.deleteProperty(prototype, method)
    }
  }
}
