export interface DataPackage {
  checksum: string
  item_name_groups: {
    [key: string]: string[]
  }
  item_name_to_id: {
    [key: string]: number
  }
  location_name_groups: {
    [key: string]: string[]
  }
  location_name_to_id: {
    [key: string]: number
  }
}
