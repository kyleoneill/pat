import type { RouteRecordRaw } from 'vue-router'

declare module 'vue-router' {
  interface RouteMeta {
    sidebar?: {
      label: string
      order: number
      section?: 'main' | 'account'
    }
  }
}

interface SidebarItem {
  name: string
  path: string
  order: number
  section: 'main' | 'account'
  children: SidebarItem[]
}

// Routes opt into navigation with sidebar metadata. Unlabelled grouping routes
// contribute their path to their children without adding a sidebar entry.
export function getSidebarItems(routes: readonly RouteRecordRaw[], parentPath = ''): SidebarItem[] {
  return routes
    .flatMap<SidebarItem>((route) => {
      const path = route.path.startsWith('/')
        ? route.path
        : `${parentPath.replace(/\/$/, '')}/${route.path}`.replace(/\/$/, '') || '/'
      const children = getSidebarItems(route.children ?? [], path)
      const sidebar = route.meta?.sidebar
      if (!sidebar) return children
      return [
        {
          name: sidebar.label,
          path,
          order: sidebar.order,
          section: sidebar.section ?? 'main',
          children
        }
      ]
    })
    .sort((a, b) => a.order - b.order)
}
