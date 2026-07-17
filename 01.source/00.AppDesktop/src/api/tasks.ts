import { invoke } from '@tauri-apps/api/core'
import type { Task, Project, NewTodo, TaskFilter } from '../types'

export const listTasks = (filter: TaskFilter) => invoke<Task[]>('list_tasks_cmd', { filter })
export const createTodo = (todo: NewTodo) => invoke<number>('create_todo_cmd', { todo })
export const setStatus = (id: number, status: string) =>
  invoke<void>('set_task_status_cmd', { id, status })
export const deleteTodo = (id: number) => invoke<void>('delete_todo_cmd', { id })
export const listProjects = () => invoke<Project[]>('list_projects_cmd')
