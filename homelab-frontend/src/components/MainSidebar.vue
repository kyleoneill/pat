<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { getSidebarItems } from '@/router/sidebar'

const route = useRoute()
const sidebarItems = getSidebarItems(useRouter().options.routes)
const features = sidebarItems.filter((item) => item.section === 'main')
const accountPages = sidebarItems.filter((item) => item.section === 'account')
const activeFeature = computed(() =>
  features.find(
    (feature) =>
      route.path === feature.path ||
      (feature.path !== '/' && route.path.startsWith(feature.path + '/'))
  )
)
</script>

<template>
  <div class="sidebar">
    <nav aria-label="Main navigation">
      <ul>
        <li v-for="feature in features" :key="feature.path">
          <RouterLink :to="feature.path" :class="{ 'active-feature': activeFeature === feature }">
            {{ feature.name }}
          </RouterLink>
          <ul
            v-if="activeFeature === feature && feature.children.length"
            :id="`submenu-${feature.name}`"
            class="submenu"
          >
            <li v-for="child in feature.children" :key="child.path">
              <RouterLink :to="child.path">{{ child.name }}</RouterLink>
            </li>
          </ul>
        </li>
        <li class="separator" aria-hidden="true"><hr /></li>
        <li v-for="page in accountPages" :key="page.path">
          <RouterLink :to="page.path">{{ page.name }}</RouterLink>
        </li>
        <li class="separator" aria-hidden="true"><hr /></li>
        <li><a @click="$emit('logout')">Logout</a></li>
      </ul>
    </nav>
  </div>
</template>

<style scoped>
.sidebar {
  line-height: 1.5;
  margin-right: 2rem;

  padding-right: 1rem;
  border-right-color: var(--vt-c-text-light-2);
  border-right-style: solid;
  border-right-width: thin;
}

.sidebar hr {
  margin-bottom: 0.25rem;
}

nav {
  width: 100%;
  font-size: 20px;
  margin-top: 2rem;
}

nav a.router-link-active {
  color: var(--color-text);
}

.active-feature {
  color: var(--color-text);
}
.submenu {
  list-style: none;
  padding: 0.4rem 0 0 1rem;
  font-size: var(--small-text-size);
}
.submenu li:last-child {
  padding-bottom: 0;
}
.separator {
  padding-bottom: 0;
}

nav a.router-link-active:hover {
  background-color: transparent;
}

nav a {
  border-left: 1px solid var(--color-border);
  cursor: pointer;
}

nav a:first-of-type {
  border: 0;
}

nav > ul {
  list-style-type: None;
  padding-left: 0;
  padding-top: 5px;
  padding-bottom: 5px;
}

li {
  padding-bottom: 0.5rem;
}
</style>
