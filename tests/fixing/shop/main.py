"""Repairs a file that the program imports."""

from stock import Stock, cheapest

stock = Stock()
stock.put("pen", 3)
stock.put("cup", 5)
print(stock.last.name, cheapest(stock).name)
